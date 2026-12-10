//! One source-preparation worker, driven by actual encoder-start events.
//! It shares the normal source cache and never starts another encoder.

use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

use super::progress::ProgressCallback;
use super::types::Channel;
use super::CancelFlag;

pub(super) fn on_encoding_started(
    callback: ProgressCallback,
    sender: Sender<Channel>,
    channel: Channel,
) -> ProgressCallback {
    let started = std::sync::atomic::AtomicBool::new(false);
    Arc::new(move |progress| {
        if progress.phase == "encoding" && !started.swap(true, Ordering::Relaxed) {
            let _ = sender.send(channel);
        }
        callback(progress);
    })
}

pub(super) fn run(
    starts: Receiver<Channel>,
    channels: &[Channel],
    cancel: &CancelFlag,
    // False means no source exists for this channel: try the next selection.
    mut prepare: impl FnMut(Channel) -> bool,
) {
    let mut started = Vec::new();
    let mut attempted = Vec::new();
    for channel in starts {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        if started.contains(&channel) {
            continue;
        }
        started.push(channel);
        if let Some(index) = channels.iter().position(|candidate| *candidate == channel) {
            for next in channels.iter().skip(index + 1).copied() {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                if !started.contains(&next) && !attempted.contains(&next) {
                    attempted.push(next);
                    if prepare(next) {
                        break;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::worker::new_cancel_flag;
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn preparation_and_finalization_do_not_trigger_speculative_reads() {
        let (send, receive) = mpsc::channel();
        let callback = on_encoding_started(Arc::new(|_| {}), send, Channel::Front);
        let preparing =
            super::super::progress::Reporter::new(callback.clone(), "preparing", "test", 10.0);
        preparing.emit(10.0);
        assert!(receive.try_recv().is_err());
        let encoding =
            super::super::progress::Reporter::new(callback.clone(), "encoding", "test", 10.0);
        encoding.emit(0.0);
        assert_eq!(receive.recv().unwrap(), Channel::Front);
        encoding.emit(5.0);
        preparing.emit(0.0);
        let finalizing =
            super::super::progress::Reporter::new(callback, "finalizing", "test", 10.0);
        finalizing.emit(0.0);
        assert!(receive.try_recv().is_err());
    }

    #[test]
    fn prepares_only_the_next_channel_after_real_encoder_start() {
        let cancel = new_cancel_flag();
        let (send, receive) = mpsc::channel();
        let (prepared, ready) = mpsc::channel();
        std::thread::scope(|scope| {
            let cancel = &cancel;
            scope.spawn(move || {
                run(
                    receive,
                    &[Channel::Front, Channel::Interior, Channel::Rear],
                    cancel,
                    |channel| {
                        prepared.send(channel).unwrap();
                        true
                    },
                );
            });
            assert!(ready.try_recv().is_err());
            send.send(Channel::Front).unwrap();
            assert_eq!(ready.recv().unwrap(), Channel::Interior);
            // Further tiers/windows/fallback for Front do not fetch Rear early.
            send.send(Channel::Front).unwrap();
            send.send(Channel::Interior).unwrap();
            assert_eq!(ready.recv().unwrap(), Channel::Rear);
            drop(send);
        });
        assert!(ready.try_recv().is_err());
    }

    #[test]
    fn uses_only_selected_channels_and_stops_before_new_work_on_cancel() {
        let (send, receive) = mpsc::channel();
        send.send(Channel::Front).unwrap();
        send.send(Channel::Rear).unwrap();
        drop(send);
        let cancel = new_cancel_flag();
        let mut prepared = Vec::new();
        run(
            receive,
            &[Channel::Front, Channel::Rear],
            &cancel,
            |channel| {
                prepared.push(channel);
                cancel.store(true, Ordering::Relaxed);
                true
            },
        );
        assert_eq!(prepared, vec![Channel::Rear]);

        let (send, receive) = mpsc::channel();
        send.send(Channel::Front).unwrap();
        drop(send);
        run(receive, &[Channel::Front, Channel::Rear], &cancel, |_| {
            panic!("cancelled prefetch must not prepare anything")
        });
    }

    #[test]
    fn repeated_tiers_do_not_repeat_preparation_or_hide_other_channels() {
        let (send, receive) = mpsc::channel();
        for channel in [
            Channel::Front,
            Channel::Front,
            Channel::Interior,
            Channel::Rear,
        ] {
            send.send(channel).unwrap();
        }
        drop(send);
        let mut attempts = Vec::new();
        run(
            receive,
            &[Channel::Front, Channel::Interior, Channel::Rear],
            &new_cancel_flag(),
            |channel| {
                attempts.push(channel);
                true
            },
        );
        assert_eq!(attempts, vec![Channel::Interior, Channel::Rear]);
    }

    #[test]
    fn skips_absent_channels_without_waiting_for_an_encode_that_cannot_start() {
        let (send, receive) = mpsc::channel();
        send.send(Channel::Front).unwrap();
        drop(send);
        let mut checked = Vec::new();
        run(
            receive,
            &[Channel::Front, Channel::Interior, Channel::Rear],
            &new_cancel_flag(),
            |channel| {
                checked.push(channel);
                channel != Channel::Interior
            },
        );
        assert_eq!(checked, vec![Channel::Interior, Channel::Rear]);
    }
}
