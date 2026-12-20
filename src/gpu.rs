use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;

#[derive(Debug, Clone)]
pub struct GpuSample {
    pub name: String,
    pub utilization_gpu: f64,
    pub utilization_memory: Option<u32>,
    pub memory_used: u64,
    pub memory_total: u64,
    pub temperature_c: Option<u32>,
    pub power_w: Option<f64>,
    pub fan_percent: Option<u32>,
}

pub struct GpuMonitor {
    nvml: Option<Nvml>,
    index: u32,
    name: Option<String>,
}

impl GpuMonitor {
    pub fn new() -> Self {
        let nvml = Nvml::init().ok();
        let name = nvml
            .as_ref()
            .and_then(|nvml| nvml.device_by_index(0).ok())
            .and_then(|device| device.name().ok());
        Self {
            nvml,
            index: 0,
            name,
        }
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn sample(&self) -> Option<GpuSample> {
        let nvml = self.nvml.as_ref()?;
        let device = nvml.device_by_index(self.index).ok()?;
        let name = self
            .name
            .clone()
            .or_else(|| device.name().ok())
            .unwrap_or_else(|| "NVIDIA GPU".to_string());
        let utilization = device.utilization_rates().ok();
        let memory = device.memory_info().ok();
        let temperature_c = device.temperature(TemperatureSensor::Gpu).ok();
        let power_w = device.power_usage().ok().map(|mw| f64::from(mw) / 1000.0);
        let fan_percent = device.fan_speed(0).ok();

        Some(GpuSample {
            name,
            utilization_gpu: utilization
                .as_ref()
                .map_or(0.0, |value| f64::from(value.gpu)),
            utilization_memory: utilization.as_ref().map(|value| value.memory),
            memory_used: memory.as_ref().map_or(0, |value| value.used),
            memory_total: memory.as_ref().map_or(0, |value| value.total),
            temperature_c,
            power_w,
            fan_percent,
        })
    }
}
