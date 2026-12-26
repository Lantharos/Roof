use std::future;
use std::io;
use std::pin::{Pin, pin};
use std::task::{Context, Poll};

use async_channel::{Receiver, Sender};
use futures_lite::Stream;
use zbus::message::Sequence;
use zbus::runtime::traits::TaskHandle;
use zbus::{Connection, MatchRule, Message, MessageStream};

/// The signals a watcher follows on a connection. zbus stops reading a connection, replies
/// included, while a stream on it is full, so the streams are emptied as signals come, whatever
/// the watcher waits for meanwhile.
///
/// zbus gives a rule every signal of the connection that fits it, whichever service sent it, so a
/// rule names a path or an interface of its service too.
pub struct Signals(Receiver<zbus::Result<Message>>);

impl Signals {
    pub async fn follow(
        connection: &Connection,
        rules: impl IntoIterator<Item = MatchRule<'_>>,
    ) -> zbus::Result<Self> {
        let (follow, followed) = async_channel::unbounded();
        let (heard, signals) = async_channel::unbounded();
        connection
            .spawn("signals", collect(followed, heard))
            .detach();
        for rule in rules {
            let stream = MessageStream::for_match_rule(rule, connection, None).await?;
            let _ = follow.try_send(stream);
        }
        Ok(Self(signals))
    }

    pub async fn next(&self) -> zbus::Result<Message> {
        self.0
            .recv()
            .await
            .unwrap_or_else(|_| Err(io::Error::from(io::ErrorKind::NotConnected).into()))
    }

    /// Waits for a signal and takes all that have come, so a burst is dealt with at once.
    pub async fn changed(&self) -> zbus::Result<Vec<Message>> {
        let mut signals = vec![self.next().await?];
        while let Ok(signal) = self.0.try_recv() {
            signals.push(signal?);
        }
        Ok(signals)
    }
}

/// Hands over what comes in on the streams in the order the connection read it, until nobody
/// listens or the connection ends.
async fn collect(followed: Receiver<MessageStream>, heard: Sender<zbus::Result<Message>>) {
    let mut unwanted = pin!(heard.closed());
    let mut followed = pin!(followed);
    let mut streams = Vec::new();
    future::poll_fn(|context| {
        if unwanted.as_mut().poll(context).is_ready() {
            return Poll::Ready(());
        }
        let complete = loop {
            match followed.as_mut().poll_next(context) {
                Poll::Ready(Some(stream)) => streams.push(stream),
                Poll::Ready(None) => break true,
                Poll::Pending => break false,
            }
        };
        let mut signals = Vec::new();
        streams.retain_mut(|stream| read(stream, context, &mut signals));
        signals.sort_by_key(position);
        for signal in signals {
            let _ = heard.try_send(signal);
        }
        if complete && streams.is_empty() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
}

/// Takes all that waits on a stream, and returns whether more can come.
fn read(
    stream: &mut MessageStream,
    context: &mut Context<'_>,
    signals: &mut Vec<zbus::Result<Message>>,
) -> bool {
    loop {
        match Pin::new(&mut *stream).poll_next(context) {
            Poll::Ready(Some(signal)) => signals.push(signal),
            Poll::Ready(None) => return false,
            Poll::Pending => return true,
        }
    }
}

fn position(signal: &zbus::Result<Message>) -> (bool, Sequence) {
    match signal {
        Ok(signal) => (false, signal.recv_position()),
        Err(_) => (true, Sequence::default()),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;

    use futures_lite::future;
    use zbus::connection::Builder;
    use zbus::message::Type;
    use zbus::{Guid, MatchRule};

    use super::Signals;

    const PATH: &str = "/com/lantharos/Busy";
    const BUSY: &str = "com.lantharos.Busy";

    struct Busy;

    #[zbus::interface(name = "com.lantharos.Busy")]
    impl Busy {
        async fn answer(&self, #[zbus(connection)] connection: &zbus::Connection) -> u32 {
            for count in 0..1000u32 {
                connection
                    .emit_signal(None::<()>, PATH, BUSY, "Counted", &count)
                    .await
                    .expect("the signal is sent");
            }
            42
        }
    }

    #[test]
    fn a_reply_arrives_behind_a_burst_of_signals() {
        zbus::block_on(async {
            let (ours, theirs) = UnixStream::pair().expect("sockets");
            let service = Builder::unix_stream(theirs)
                .server(Guid::generate())
                .p2p()
                .serve_at(PATH, Busy)
                .build();
            let client = Builder::unix_stream(ours).p2p().build();
            let (_service, client) = future::try_zip(service, client)
                .await
                .expect("a connection");
            let rule = MatchRule::builder()
                .msg_type(Type::Signal)
                .interface(BUSY)
                .build()
                .expect("a rule");
            let signals = Signals::follow(&client, [rule]).await.expect("signals");

            let reply = client
                .call_method(None::<()>, PATH, Some(BUSY), "Answer", &())
                .await
                .expect("a reply");

            assert_eq!(reply.body().deserialize::<u32>().expect("a number"), 42);
            for count in 0..1000u32 {
                let signal = signals.next().await.expect("a signal");
                assert_eq!(signal.body().deserialize::<u32>().expect("a number"), count);
            }
        });
    }
}
