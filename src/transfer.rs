use crate::types::{Device, MockFile, TransferStatus};
use std::time::Duration;
use tokio::time::sleep;

pub async fn simulate_transfer(
    device: Device,
    files: Vec<MockFile>,
    mut on_status_change: impl FnMut(TransferStatus),
) {
    on_status_change(TransferStatus::Connecting);
    sleep(Duration::from_millis(1500)).await;

    on_status_change(TransferStatus::Transferring);
    sleep(Duration::from_millis(3000)).await;

    let success = rand::random::<f32>() > 0.2;
    if success {
        on_status_change(TransferStatus::Success);
    } else {
        on_status_change(TransferStatus::Failed);
    }
}
