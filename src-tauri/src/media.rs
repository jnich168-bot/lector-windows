use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    id: String,
    app_id: String,
    current: bool,
    playing: bool,
    title: String,
    artist: String,
    artwork: Option<String>,
    position: Option<f64>,
    duration: Option<f64>,
    rate: Option<f64>,
    can_play: bool,
    can_pause: bool,
    can_next: bool,
    can_previous: bool,
    can_seek: bool,
    can_rate: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Play,
    Pause,
    Next,
    Previous,
    Seek,
    Rate,
}

#[derive(Default)]
pub struct MediaState {
    #[cfg(windows)]
    registry: tauri::async_runtime::Mutex<native::Registry>,
}

impl MediaState {
    pub async fn disconnect(&self) {
        #[cfg(windows)]
        self.registry.lock().await.disconnect();
    }
}

#[tauri::command]
pub async fn media_sessions(state: State<'_, MediaState>) -> Result<Vec<Snapshot>, String> {
    #[cfg(windows)]
    return native::snapshots(&state).await;
    #[cfg(not(windows))]
    {
        let _ = state;
        Err("Windows media controls are unavailable".into())
    }
}

#[tauri::command]
pub async fn media_control(
    state: State<'_, MediaState>,
    id: String,
    action: Action,
    value: Option<f64>,
) -> Result<(), String> {
    #[cfg(windows)]
    return native::control(&state, &id, action, value).await;
    #[cfg(not(windows))]
    {
        let _ = (state, id, action, value);
        Err("Windows media controls are unavailable".into())
    }
}

#[cfg(windows)]
mod native {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::{
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        },
        time::{Duration, Instant, SystemTime, UNIX_EPOCH},
    };
    use tauri::async_runtime::Mutex;
    use tokio::time::timeout;
    use windows::{
        core::Result as WinResult,
        Foundation::TypedEventHandler,
        Media::Control::{
            GlobalSystemMediaTransportControlsSession as Session,
            GlobalSystemMediaTransportControlsSessionManager as Manager,
            GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
        },
        Storage::Streams::{Buffer, DataReader, InputStreamOptions},
    };

    const UNAVAILABLE: &str = "Windows media sessions unavailable";
    const GONE: &str = "Media session closed";
    const UNSUPPORTED: &str = "Control unavailable for this player";
    const REJECTED: &str = "Player did not accept the command";
    const TICKS: f64 = 10_000_000.0;

    #[derive(Default)]
    pub(super) struct Registry {
        manager: Option<Manager>,
        sessions: Vec<Arc<Tracked>>,
        next: u64,
    }

    // Session equality in windows-rs uses COM identity. Keep the original object
    // alive so two tabs from the same browser never share (or inherit) a handle.
    struct Tracked {
        session: Session,
        id: String,
        changed: Arc<AtomicBool>,
        subscription: Option<i64>,
        metadata: Mutex<Metadata>,
    }

    #[derive(Default)]
    struct Metadata {
        title: String,
        artist: String,
        artwork: Option<String>,
        updated: Option<Instant>,
    }

    impl Drop for Tracked {
        fn drop(&mut self) {
            if let Some(token) = self.subscription {
                let _ = self.session.RemoveMediaPropertiesChanged(token);
            }
        }
    }

    impl Tracked {
        fn new(session: Session, id: String) -> Self {
            let changed = Arc::new(AtomicBool::new(true));
            let flag = changed.clone();
            let subscription = session
                .MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                    flag.store(true, Ordering::Relaxed);
                    Ok(())
                }))
                .ok();
            Self {
                session,
                id,
                changed,
                subscription,
                metadata: Mutex::default(),
            }
        }

        async fn snapshot(&self, current: bool) -> WinResult<Snapshot> {
            let mut metadata = self.metadata.lock().await;
            // A change event invalidates the cache immediately. Poll infrequently
            // as a fallback for apps which miss an event or omit notifications.
            let ttl = if self.subscription.is_some() { 30 } else { 3 };
            if self.changed.swap(false, Ordering::Relaxed)
                || metadata
                    .updated
                    .is_none_or(|time| time.elapsed().as_secs() >= ttl)
            {
                *metadata = Metadata::default();
                if let Ok(Ok(properties)) = timeout(Duration::from_millis(700), async {
                    self.session.TryGetMediaPropertiesAsync()?.await
                })
                .await
                {
                    metadata.title = properties.Title().unwrap_or_default().to_string_lossy();
                    metadata.artist = properties.Artist().unwrap_or_default().to_string_lossy();
                    metadata.artwork = timeout(Duration::from_millis(500), artwork(&properties))
                        .await
                        .ok()
                        .flatten();
                    metadata.updated = Some(Instant::now());
                }
            }

            let playback = self.session.GetPlaybackInfo()?;
            let controls = playback.Controls()?;
            let playing = playback.PlaybackStatus()? == Status::Playing;
            let rate = playback
                .PlaybackRate()
                .and_then(|r| r.Value())
                .ok()
                .filter(|r| r.is_finite() && *r > 0.0);
            let toggle = controls.IsPlayPauseToggleEnabled().unwrap_or(false);
            let timeline = Timeline::read(&self.session);
            Ok(Snapshot {
                id: self.id.clone(),
                app_id: self.session.SourceAppUserModelId()?.to_string_lossy(),
                current,
                playing,
                title: metadata.title.clone(),
                artist: metadata.artist.clone(),
                artwork: metadata.artwork.clone(),
                position: timeline.as_ref().map(|t| t.position(playing, rate)),
                duration: timeline.as_ref().map(Timeline::duration),
                rate,
                can_play: controls.IsPlayEnabled().unwrap_or(false) || toggle,
                can_pause: controls.IsPauseEnabled().unwrap_or(false) || toggle,
                can_next: controls.IsNextEnabled().unwrap_or(false),
                can_previous: controls.IsPreviousEnabled().unwrap_or(false),
                can_seek: timeline.is_some()
                    && controls.IsPlaybackPositionEnabled().unwrap_or(false),
                can_rate: controls.IsPlaybackRateEnabled().unwrap_or(false),
            })
        }
    }

    async fn artwork(properties: &Properties) -> Option<String> {
        // Take only small raster thumbnails from the session, never a URL.
        let open = properties.Thumbnail().ok()?.OpenReadAsync().ok()?;
        let read = {
            let stream = open.await.ok()?;
            let size = stream.Size().ok()?;
            if !(1..=192 * 1024).contains(&size) {
                return None;
            }
            let buffer = Buffer::Create(size as u32).ok()?;
            stream
                .ReadAsync(&buffer, size as u32, InputStreamOptions::None)
                .ok()?
        };
        let buffer = read.await.ok()?;
        let mut bytes = vec![0; buffer.Length().ok()? as usize];
        DataReader::FromBuffer(&buffer)
            .ok()?
            .ReadBytes(&mut bytes)
            .ok()?;
        let mime = if bytes.starts_with(b"\xff\xd8\xff") {
            "jpeg"
        } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            "png"
        } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
            "webp"
        } else {
            return None;
        };
        Some(format!(
            "data:image/{mime};base64,{}",
            STANDARD.encode(bytes)
        ))
    }

    struct Timeline {
        start: i64,
        end: i64,
        reported: i64,
        elapsed: f64,
        min: i64,
        max: i64,
    }

    impl Timeline {
        fn read(session: &Session) -> Option<Self> {
            let timeline = session.GetTimelineProperties().ok()?;
            let start = timeline.StartTime().ok()?.Duration;
            let end = timeline.EndTime().ok()?.Duration;
            let reported = timeline.Position().ok()?.Duration;
            if end.checked_sub(start)? <= 0 || !(start..=end).contains(&reported) {
                return None;
            }
            // Windows timestamps use 100 ns ticks since 1601. Many sources only
            // update position on play, pause and seek, not on every clock tick.
            let elapsed = timeline
                .LastUpdatedTime()
                .ok()
                .and_then(|time| {
                    let unix_ticks = time.UniversalTime.checked_sub(116_444_736_000_000_000)?;
                    if unix_ticks <= 0 {
                        return None;
                    }
                    let then = UNIX_EPOCH + Duration::from_secs_f64(unix_ticks as f64 / TICKS);
                    SystemTime::now().duration_since(then).ok()
                })
                .unwrap_or_default()
                .as_secs_f64();
            let min = timeline.MinSeekTime().map(|t| t.Duration).unwrap_or(start);
            let max = timeline.MaxSeekTime().map(|t| t.Duration).unwrap_or(end);
            let (min, max) = if max > min { (min, max) } else { (start, end) };
            Some(Self {
                start,
                end,
                reported,
                elapsed,
                min,
                max,
            })
        }

        fn duration(&self) -> f64 {
            (self.end - self.start) as f64 / TICKS
        }

        fn position(&self, playing: bool, rate: Option<f64>) -> f64 {
            let reported = (self.reported - self.start) as f64 / TICKS;
            let delta = if playing {
                self.elapsed * rate.unwrap_or(1.0)
            } else {
                0.0
            };
            (reported + delta).min(self.duration())
        }

        fn seek(&self, seconds: f64) -> Option<i64> {
            if !(0.0..=self.duration()).contains(&seconds) {
                return None;
            }
            let target = self.start.checked_add((seconds * TICKS).round() as i64)?;
            (self.min..=self.max).contains(&target).then_some(target)
        }
    }

    impl Registry {
        pub(super) fn disconnect(&mut self) {
            self.sessions.clear();
            self.manager = None;
            // Do not recycle IDs after switching profiles.
        }

        async fn refresh(&mut self) -> Result<Option<Session>, String> {
            if self.manager.is_none() {
                let request = Manager::RequestAsync().map_err(|_| UNAVAILABLE)?;
                self.manager = Some(
                    timeout(Duration::from_secs(3), request)
                        .await
                        .map_err(|_| UNAVAILABLE)?
                        .map_err(|_| UNAVAILABLE)?,
                );
            }
            let manager = self.manager.as_ref().ok_or(UNAVAILABLE)?;
            let current = manager.GetCurrentSession().ok();
            let Ok(live) = manager.GetSessions() else {
                self.disconnect();
                return Err(UNAVAILABLE.into());
            };
            let live: Vec<_> = live.into_iter().collect();
            self.sessions.retain(|entry| live.contains(&entry.session));
            for session in live {
                if !self.sessions.iter().any(|entry| entry.session == session) {
                    self.next += 1;
                    self.sessions
                        .push(Arc::new(Tracked::new(session, self.next.to_string())));
                }
            }
            Ok(current)
        }
    }

    pub(super) async fn snapshots(state: &MediaState) -> Result<Vec<Snapshot>, String> {
        let (entries, current) = {
            let mut registry = state.registry.lock().await;
            let current = registry.refresh().await?;
            (registry.sessions.clone(), current)
        };
        let mut result = Vec::new();
        for entry in entries {
            // A session might close between enumeration and reading its state.
            if let Ok(snapshot) = entry
                .snapshot(current.as_ref() == Some(&entry.session))
                .await
            {
                result.push(snapshot);
            }
        }
        Ok(result)
    }

    pub(super) async fn control(
        state: &MediaState,
        id: &str,
        action: Action,
        value: Option<f64>,
    ) -> Result<(), String> {
        let session = {
            let mut registry = state.registry.lock().await;
            registry.refresh().await?;
            registry
                .sessions
                .iter()
                .find(|entry| entry.id == id)
                .ok_or(GONE)?
                .session
                .clone()
        };
        let playback = session.GetPlaybackInfo().map_err(|_| GONE)?;
        let controls = playback.Controls().map_err(|_| GONE)?;
        let status = playback.PlaybackStatus().map_err(|_| GONE)?;
        let toggle = controls.IsPlayPauseToggleEnabled().unwrap_or(false);
        let operation = match action {
            Action::Play if status == Status::Playing => return Ok(()),
            Action::Pause if status == Status::Paused || status == Status::Stopped => return Ok(()),
            Action::Play if controls.IsPlayEnabled().unwrap_or(false) => session.TryPlayAsync(),
            Action::Pause if controls.IsPauseEnabled().unwrap_or(false) => session.TryPauseAsync(),
            Action::Play if toggle && (status == Status::Paused || status == Status::Stopped) => {
                session.TryTogglePlayPauseAsync()
            }
            Action::Pause if toggle && status == Status::Playing => {
                session.TryTogglePlayPauseAsync()
            }
            Action::Next if controls.IsNextEnabled().unwrap_or(false) => session.TrySkipNextAsync(),
            Action::Previous if controls.IsPreviousEnabled().unwrap_or(false) => {
                session.TrySkipPreviousAsync()
            }
            Action::Seek if controls.IsPlaybackPositionEnabled().unwrap_or(false) => {
                let target = Timeline::read(&session)
                    .and_then(|t| t.seek(value?))
                    .ok_or(UNSUPPORTED)?;
                session.TryChangePlaybackPositionAsync(target)
            }
            Action::Rate if controls.IsPlaybackRateEnabled().unwrap_or(false) => {
                let rate = value
                    .filter(|r| (0.5..=3.0).contains(r))
                    .ok_or(UNSUPPORTED)?;
                session.TryChangePlaybackRateAsync(rate)
            }
            _ => return Err(UNSUPPORTED.into()),
        }
        .map_err(|_| REJECTED)?;
        if matches!(
            timeout(Duration::from_secs(3), operation).await,
            Ok(Ok(true))
        ) {
            Ok(())
        } else {
            Err(REJECTED.into())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn sample() -> Timeline {
            Timeline {
                start: 10_000_000,
                end: 610_000_000,
                min: 20_000_000,
                max: 605_000_000,
                reported: 100_000_000,
                elapsed: 2.5,
            }
        }

        #[test]
        fn timeline_advances_only_when_playing() {
            let mut timeline = sample();
            assert_eq!(timeline.position(false, Some(1.2)), 9.0);
            assert_eq!(timeline.position(true, Some(1.2)), 12.0);
            assert_eq!(timeline.position(true, None), 11.5);
            timeline.elapsed = 120.0;
            assert_eq!(timeline.position(true, Some(1.2)), 60.0);
        }

        #[test]
        fn seek_is_relative_to_track_start_and_checks_player_bounds() {
            let timeline = sample();
            assert_eq!(timeline.seek(10.25), Some(112_500_000));
            assert_eq!(timeline.seek(1.0), Some(timeline.min));
            assert_eq!(timeline.seek(59.5), Some(timeline.max));
            for position in [f64::NAN, f64::INFINITY, -1.0, 0.0, 59.9, 1000.0] {
                assert_eq!(timeline.seek(position), None);
            }
        }
    }
}
