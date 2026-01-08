use async_trait::async_trait;
use rscada_core::domain::acquisition::{Driver, DriverStatus, TagValue, Value, Quality};
use rscada_core::domain::device::Tag;
use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct SimulationDriver {
    status: DriverStatus,
}

impl SimulationDriver {
    pub fn new() -> Self {
        Self {
            status: DriverStatus::Disconnected,
        }
    }
}

#[async_trait]
impl Driver for SimulationDriver {
    async fn connect(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        self.status = DriverStatus::Connected;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        self.status = DriverStatus::Disconnected;
        Ok(())
    }

    async fn read_tags(&mut self, tags: &[Tag]) -> Result<Vec<TagValue>, Box<dyn Error + Send + Sync>> {
        let mut results = Vec::new();
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();

        for tag in tags {
            let val = match tag.address.as_str() {
                "random" => Value::Float64(rand::random::<f64>() * 100.0),
                "sine" => Value::Float64((now.sin() + 1.0) * 50.0), // 0-100 sine wave
                "ramp" => Value::Float64(now % 100.0),
                "bool" => Value::Bool(now as u64 % 2 == 0),
                _ => {
                    // Default behavior based on tag name if address is unknown
                    if tag.name.to_lowercase().contains("temp") {
                        Value::Float64(20.0 + (now.sin() * 5.0))
                    } else if tag.name.to_lowercase().contains("status") {
                        Value::Bool(true)
                    } else {
                         Value::Float64(0.0)
                    }
                }
            };

            results.push(TagValue::new(val, Quality::Good));
        }
        Ok(results)
    }

    async fn write_tag(&mut self, _tag: &Tag, _value: Value) -> Result<(), Box<dyn Error + Send + Sync>> {
        // Simulation write does nothing
        Ok(())
    }

    fn status(&self) -> DriverStatus {
        self.status
    }
}
