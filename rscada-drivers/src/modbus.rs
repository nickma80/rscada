use rscada_core::domain::acquisition::{Driver, DriverStatus, Quality, TagValue, Value};
use rscada_core::domain::device::{DataType, Tag};
use async_trait::async_trait;
use std::error::Error;
use std::net::SocketAddr;
use tokio::sync::Mutex;
use tokio_modbus::client::{Context, tcp};
use tokio_modbus::prelude::*;
use tracing::{info, warn, error};

pub struct ModbusTcpDriver {
    ip: String,
    port: u16,
    slave_id: u8,
    ctx: Option<Mutex<Context>>, // Use Mutex to satisfy Sync
    status: DriverStatus,
}

impl ModbusTcpDriver {
    pub fn new(ip: String, port: u16, slave_id: u8) -> Self {
        Self {
            ip,
            port,
            slave_id,
            ctx: None,
            status: DriverStatus::Disconnected,
        }
    }

    /// 解析 Modbus 地址 (Static, no self)
    fn parse_address(addr_str: &str) -> Option<(u16, u16)> {
        if let Ok(addr) = addr_str.parse::<u16>() {
            if addr >= 40001 && addr <= 49999 {
                return Some((4, addr - 40001));
            } else if addr >= 30001 && addr <= 39999 {
                return Some((3, addr - 30001));
            } else if addr >= 10001 && addr <= 19999 {
                return Some((1, addr - 10001));
            } else if addr >= 1 && addr <= 9999 {
                return Some((0, addr - 1));
            }
        }
        None
    }

    /// 转换寄存器数据为 Value
    fn registers_to_value(words: &[u16], data_type: &DataType) -> Value {
        match data_type {
            DataType::UInt16 => Value::UInt64(words[0] as u64),
            DataType::Int16 => Value::Int64(words[0] as i16 as i64),
            DataType::UInt32 => {
                if words.len() >= 2 {
                    let val = ((words[0] as u32) << 16) | (words[1] as u32);
                    Value::UInt64(val as u64)
                } else {
                    Value::Null
                }
            },
            DataType::Int32 => {
                if words.len() >= 2 {
                    let val = ((words[0] as u32) << 16) | (words[1] as u32);
                    Value::Int64(val as i32 as i64)
                } else {
                    Value::Null
                }
            },
            DataType::Float32 => {
                if words.len() >= 2 {
                    let val = ((words[0] as u32) << 16) | (words[1] as u32);
                    Value::Float64(f32::from_bits(val) as f64)
                } else {
                    Value::Null
                }
            },
             DataType::Boolean => {
                Value::Bool(words[0] > 0)
            },
            _ => Value::Null
        }
    }
}

#[async_trait]
impl Driver for ModbusTcpDriver {
    async fn connect(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        self.status = DriverStatus::Connecting;
        let addr_str = format!("{}:{}", self.ip, self.port);
        let socket_addr: SocketAddr = addr_str.parse()?;

        match tcp::connect_slave(socket_addr, Slave(self.slave_id)).await {
            Ok(ctx) => {
                self.ctx = Some(Mutex::new(ctx));
                self.status = DriverStatus::Connected;
                info!("Modbus TCP connected to {}", addr_str);
                Ok(())
            }
            Err(e) => {
                self.status = DriverStatus::Faulted;
                error!("Modbus TCP connection failed: {}", e);
                Err(Box::new(e))
            }
        }
    }

    async fn disconnect(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        if let Some(mutex) = self.ctx.as_ref() {
            let mut ctx = mutex.lock().await;
            let _ = ctx.disconnect().await;
        }
        self.ctx = None;
        self.status = DriverStatus::Disconnected;
        Ok(())
    }

    async fn read_tags(&mut self, tags: &[Tag]) -> Result<Vec<TagValue>, Box<dyn Error + Send + Sync>> {
        if self.ctx.is_none() {
             return Err("Driver not connected".into());
        }
        // Clone mutex to avoid holding self borrow across await if needed, 
        // but here we just need to lock it.
        // We cannot move out of self.ctx, so we reference it.
        let mutex = self.ctx.as_ref().unwrap();
        let mut ctx = mutex.lock().await;
        
        let mut results = Vec::new();

        for tag in tags {
            if let Some((func, offset)) = Self::parse_address(&tag.address) {
                // Determine read logic
                let read_result = match func {
                    4 => { // Holding Register
                        let count = match tag.data_type {
                            DataType::UInt32 | DataType::Int32 | DataType::Float32 => 2,
                            DataType::Float64 => 4,
                            _ => 1
                        };
                        ctx.read_holding_registers(offset, count).await
                    },
                    3 => { // Input Register
                         let count = match tag.data_type {
                            DataType::UInt32 | DataType::Int32 | DataType::Float32 => 2,
                            DataType::Float64 => 4,
                            _ => 1
                        };
                        ctx.read_input_registers(offset, count).await
                    },
                     _ => {
                        // For MVP, only implement Registers
                         Err(std::io::Error::new(std::io::ErrorKind::Other, "Unsupported function code for MVP").into())
                    }
                };

                // Handle result
                match read_result {
                    Ok(Ok(words)) => {
                        let val = Self::registers_to_value(&words, &tag.data_type);
                        results.push(TagValue::new(val, Quality::Good));
                    },
                    Ok(Err(exception)) => {
                        warn!("Modbus exception for tag {}: {:?}", tag.name, exception);
                        results.push(TagValue::new(Value::Null, Quality::Bad));
                    },
                    Err(e) => {
                        warn!("Read tag {} failed: {}", tag.name, e);
                        results.push(TagValue::new(Value::Null, Quality::Bad));
                    }
                }
            } else {
                 results.push(TagValue::new(Value::Null, Quality::Bad));
            }
        }

        Ok(results)
    }

    async fn write_tag(&mut self, tag: &Tag, value: Value) -> Result<(), Box<dyn Error + Send + Sync>> {
         if self.ctx.is_none() {
             return Err("Driver not connected".into());
        }
        let mutex = self.ctx.as_ref().unwrap();
        let mut ctx = mutex.lock().await;

        if let Some((func, offset)) = Self::parse_address(&tag.address) {
            match func {
                4 => { // Holding Register
                    match value {
                        Value::Int64(v) => {
                            ctx.write_single_register(offset, v as u16).await??;
                        },
                        Value::UInt64(v) => {
                            ctx.write_single_register(offset, v as u16).await??;
                        },
                         Value::Bool(v) => {
                            ctx.write_single_register(offset, if v { 1 } else { 0 }).await??;
                        },
                        _ => return Err("Unsupported write value type".into())
                    }
                },
                0 => { // Coil
                     match value {
                        Value::Bool(v) => {
                            ctx.write_single_coil(offset, v).await??;
                        },
                        _ => return Err("Coil requires boolean value".into())
                    }
                }
                _ => return Err("Write not supported for this address type".into())
            }
        }

        Ok(())
    }

    fn status(&self) -> DriverStatus {
        self.status
    }
}
