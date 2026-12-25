use std::collections::VecDeque;
use std::future::{self, Future};
use std::io;
use std::pin::{Pin, pin};
use std::task::{Context, Poll};

use futures_lite::Stream;
use zbus::{Connection, MatchRule, Message, MessageStream};

/// The signals a watcher follows on a connection. zbus stops reading a connection, replies
/// included, while a stream on it is full, so calls on the same connection go through `during`.
#[derive(Default)]
pub struct Signals {
    streams: Vec<MessageStream>,
    waiting: VecDeque<zbus::Result<Message>>,
}

impl Signals {
    pub async fn follow<const N: usize>(
        connection: &Connection,
        rules: [MatchRule<'_>; N],
    ) -> zbus::Result<Self> {
        let mut signals = Self::default();
        for rule in rules {
            signals.add(connection, rule).await?;
        }
        Ok(signals)
    }

    pub async fn add(&mut self, connection: &Connection, rule: MatchRule<'_>) -> zbus::Result<()> {
        let stream = self
            .during(MessageStream::for_match_rule(rule, connection, None))
            .await?;
        self.streams.push(stream);
        Ok(())
    }

    pub async fn during<T>(&mut self, work: impl Future<Output = T>) -> T {
        let mut work = pin!(work);
        future::poll_fn(|context| {
            self.collect(context);
            work.as_mut().poll(context)
        })
        .await
    }

    pub async fn next(&mut self) -> zbus::Result<Message> {
        future::poll_fn(|context| {
            if self.waiting.is_empty() {
                self.collect(context);
            }
            match self.waiting.pop_front() {
                Some(message) => Poll::Ready(message),
                None => self.pending(),
            }
        })
        .await
    }

    /// Waits for a signal and takes all that have come, so a burst is dealt with at once.
    pub async fn changed(&mut self) -> zbus::Result<Vec<Message>> {
        future::poll_fn(|context| {
            self.collect(context);
            if self.waiting.is_empty() {
                return self.pending();
            }
            Poll::Ready(self.waiting.drain(..).collect())
        })
        .await
    }

    fn collect(&mut self, context: &mut Context<'_>) {
        let waiting = &mut self.waiting;
        self.streams.retain_mut(|stream| {
            loop {
                match Pin::new(&mut *stream).poll_next(context) {
                    Poll::Ready(Some(message)) => waiting.push_back(message),
                    Poll::Ready(None) => return false,
                    Poll::Pending => return true,
                }
            }
        });
    }

    fn pending<T>(&self) -> Poll<zbus::Result<T>> {
        if self.streams.is_empty() {
            Poll::Ready(Err(io::Error::from(io::ErrorKind::NotConnected).into()))
        } else {
            Poll::Pending
        }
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
            let mut signals = Signals::follow(&client, [rule]).await.expect("signals");

            let reply = signals
                .during(client.call_method(None::<()>, PATH, Some(BUSY), "Answer", &()))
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
