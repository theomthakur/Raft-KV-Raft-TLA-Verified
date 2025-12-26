use crate::NodeId;

pub trait Transport {
    fn send<T: serde::Serialize>(&self, to: NodeId, msg: &T) -> Result<(), String>;
}

pub struct NoopTransport;

impl Transport for NoopTransport {
    fn send<T: serde::Serialize>(&self, _to: NodeId, _msg: &T) -> Result<(), String> {
        // For tests and local single-node runs
        Ok(())
    }
}
