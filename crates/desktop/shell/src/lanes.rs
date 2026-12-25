use std::cell::RefCell;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::rc::Rc;

use async_channel::Receiver;
use async_executor::LocalExecutor;

pub(crate) trait Worker: 'static {
    type Job;
    type Lane: Clone + Eq + Hash;

    fn lane(job: &Self::Job) -> Self::Lane;

    /// Whether a job makes one that still waits in its lane pointless.
    fn replaces(newer: &Self::Job, waiting: &Self::Job) -> bool;

    async fn run(&self, job: Self::Job);
}

struct Queues<W: Worker> {
    worker: W,
    waiting: RefCell<HashMap<W::Lane, VecDeque<W::Job>>>,
}

/// Runs the jobs of a lane in order and the lanes next to each other, so a service that answers
/// late holds up only the jobs that need it.
pub(crate) struct Lanes<W: Worker> {
    executor: Rc<LocalExecutor<'static>>,
    queues: Rc<Queues<W>>,
}

impl<W: Worker> Lanes<W> {
    pub(crate) fn new(executor: Rc<LocalExecutor<'static>>, worker: W) -> Self {
        let waiting = RefCell::default();
        Self {
            executor,
            queues: Rc::new(Queues { worker, waiting }),
        }
    }

    pub(crate) fn push(&self, job: W::Job) {
        match self.queues.waiting.borrow_mut().entry(W::lane(&job)) {
            Entry::Occupied(mut lane) => {
                let waiting = lane.get_mut();
                waiting.retain(|waiting| !W::replaces(&job, waiting));
                waiting.push_back(job);
            }
            Entry::Vacant(lane) => {
                let name = lane.key().clone();
                lane.insert(VecDeque::from([job]));
                self.executor
                    .spawn(self.queues.clone().drive(name))
                    .detach();
            }
        }
    }
}

impl<W: Worker> Queues<W> {
    async fn drive(self: Rc<Self>, lane: W::Lane) {
        while let Some(job) = self.next(&lane) {
            self.worker.run(job).await;
        }
    }

    fn next(&self, lane: &W::Lane) -> Option<W::Job> {
        let mut waiting = self.waiting.borrow_mut();
        let job = waiting.get_mut(lane)?.pop_front();
        if job.is_none() {
            waiting.remove(lane);
        }
        job
    }
}

/// Runs jobs on the calling thread as they come in.
pub(crate) fn serve<W: Worker>(worker: W, jobs: Receiver<W::Job>) {
    let executor = Rc::new(LocalExecutor::new());
    let lanes = Lanes::new(executor.clone(), worker);
    zbus::block_on(executor.run(async {
        while let Ok(job) = jobs.recv().await {
            lanes.push(job);
        }
    }));
}
