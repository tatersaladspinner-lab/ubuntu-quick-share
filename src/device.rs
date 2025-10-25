use crate::types::{Device, DeviceType};

pub fn get_mock_devices() -> Vec<Device> {
    vec![
        Device {
            id: "1".to_string(),
            name: "Pixel 8 Pro".to_string(),
            device_type: DeviceType::Phone,
            on_same_network: true,
        },
        Device {
            id: "2".to_string(),
            name: "Galaxy Tab S9".to_string(),
            device_type: DeviceType::Tablet,
            on_same_network: true,
        },
        Device {
            id: "3".to_string(),
            name: "MacBook Pro".to_string(),
            device_type: DeviceType::Laptop,
            on_same_network: true,
        },
        Device {
            id: "4".to_string(),
            name: "Gaming PC".to_string(),
            device_type: DeviceType::Desktop,
            on_same_network: false,
        },
        Device {
            id: "5".to_string(),
            name: "Living Room TV".to_string(),
            device_type: DeviceType::Desktop,
            on_same_network: true,
        },
        Device {
            id: "6".to_string(),
            name: "iPhone 15".to_string(),
            device_type: DeviceType::Phone,
            on_same_network: false,
        },
    ]
}
