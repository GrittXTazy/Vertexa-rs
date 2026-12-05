use std::time::{Duration, Instant};

use glium::{Display, glutin::surface::WindowSurface};
use imgui::{TreeNodeFlags, Ui};
use sysinfo::{Pid, ProcessesToUpdate, System};

const HISTORY_CAPACITY: usize = 120;
const SYSTEM_REFRESH_INTERVAL: Duration = Duration::from_millis(500);

pub struct PerformanceStats {
    frame_times_ms: Vec<f32>,
    cpu_history: Vec<f32>,
    memory_history: Vec<f32>,
    last_frame: Instant,
    last_system_refresh: Option<Instant>,
    smoothed_fps: f32,
    system: System,
    process_id: Pid,
    cpu_usage: f32,
}

impl PerformanceStats {
    pub fn new() -> Self {
        Self {
            frame_times_ms: Vec::with_capacity(HISTORY_CAPACITY),
            cpu_history: Vec::with_capacity(HISTORY_CAPACITY),
            memory_history: Vec::with_capacity(HISTORY_CAPACITY),
            last_frame: Instant::now(),
            last_system_refresh: None,
            smoothed_fps: 0.0,
            system: System::new(),
            process_id: Pid::from_u32(std::process::id()),
            cpu_usage: 0.0,
        }
    }

    pub fn record_frame(&mut self) {
        let now = Instant::now();
        let frame_time = now.duration_since(self.last_frame);
        self.last_frame = now;
        self.record_frame_time(frame_time);
    }

    fn record_frame_time(&mut self, frame_time: Duration) {
        let frame_time_ms = frame_time.as_secs_f32() * 1000.0;
        if !frame_time_ms.is_finite() || frame_time_ms <= 0.0 {
            return;
        }

        push_history(&mut self.frame_times_ms, frame_time_ms);
        let fps = 1000.0 / frame_time_ms;
        self.smoothed_fps = if self.smoothed_fps == 0.0 {
            fps
        } else {
            self.smoothed_fps * 0.9 + fps * 0.1
        };
    }

    fn refresh_system_metrics(&mut self) {
        if self
            .last_system_refresh
            .is_some_and(|last| last.elapsed() < SYSTEM_REFRESH_INTERVAL)
        {
            return;
        }

        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.system
            .refresh_processes(ProcessesToUpdate::Some(&[self.process_id]), true);
        self.cpu_usage = self.system.global_cpu_usage();

        let total_memory = self.system.total_memory();
        if total_memory > 0 {
            let used_memory = self.system.used_memory();
            push_history(
                &mut self.memory_history,
                used_memory as f32 / total_memory as f32 * 100.0,
            );
        }
        push_history(&mut self.cpu_history, self.cpu_usage);
        self.last_system_refresh = Some(Instant::now());
    }

    pub fn draw_content(
        &mut self,
        ui: &Ui,
        display: &Display<WindowSurface>,
        visible_objects: usize,
        lights: usize,
    ) {
        self.refresh_system_metrics();

        let frame_time_ms = self.frame_times_ms.last().copied().unwrap_or(0.0);
        ui.text(format!("FPS: {:.1}", self.smoothed_fps));
        ui.same_line();
        ui.text(format!("Frame: {:.2} ms", frame_time_ms));

        if !self.frame_times_ms.is_empty() {
            let average =
                self.frame_times_ms.iter().sum::<f32>() / self.frame_times_ms.len() as f32;
            let minimum = self
                .frame_times_ms
                .iter()
                .copied()
                .fold(f32::INFINITY, f32::min);
            let maximum = self.frame_times_ms.iter().copied().fold(0.0, f32::max);
            ui.text(format!(
                "Frame time avg/min/max: {:.2} / {:.2} / {:.2} ms",
                average, minimum, maximum
            ));
        }

        ui.plot_lines("Frame time (ms)", &self.frame_times_ms)
            .graph_size([280.0, 70.0])
            .scale_min(0.0)
            .build();

        ui.separator();
        ui.text("CPU");
        ui.text(format!("System usage: {:.1}%", self.cpu_usage));
        if let Some(process) = self.system.process(self.process_id) {
            ui.text(format!("Vertexa process: {:.1}%", process.cpu_usage()));
        } else {
            ui.text("Vertexa process: unavailable");
        }
        ui.plot_lines("System CPU (%)", &self.cpu_history)
            .graph_size([280.0, 60.0])
            .scale_min(0.0)
            .scale_max(100.0)
            .build();
        if ui.collapsing_header("Per-core CPU", TreeNodeFlags::empty()) {
            for (index, cpu) in self.system.cpus().iter().enumerate() {
                ui.text(format!("Core {index}: {:.1}%", cpu.cpu_usage()));
            }
        }

        ui.separator();
        ui.text("Memory");
        let total_memory = self.system.total_memory();
        let used_memory = self.system.used_memory();
        ui.text(format!(
            "System used: {} / {} MiB ({} MiB available)",
            used_memory / 1_048_576,
            total_memory / 1_048_576,
            self.system.available_memory() / 1_048_576,
        ));
        if let Some(process) = self.system.process(self.process_id) {
            ui.text(format!(
                "Vertexa process: {} MiB",
                process.memory() / 1_048_576
            ));
        } else {
            ui.text("Vertexa process memory: unavailable");
        }
        ui.plot_lines("System memory (%)", &self.memory_history)
            .graph_size([280.0, 60.0])
            .scale_min(0.0)
            .scale_max(100.0)
            .build();

        ui.separator();
        ui.text("GPU / OpenGL");
        ui.text_wrapped(format!(
            "Renderer: {}",
            display.get_opengl_renderer_string()
        ));
        ui.text_wrapped(format!("Vendor: {}", display.get_opengl_vendor_string()));
        ui.text_wrapped(format!("OpenGL: {}", display.get_opengl_version_string()));
        ui.text_wrapped("GPU utilization: unavailable (not exposed by the active OpenGL driver)");

        ui.separator();
        ui.text(format!("Visible objects: {visible_objects}"));
        ui.text(format!("Lights: {lights}"));
        ui.text_colored([1.0, 0.7, 0.0, 1.0], "Frame budget: 16.67 ms (60 FPS)");
    }
}

fn push_history(history: &mut Vec<f32>, value: f32) {
    if history.len() == HISTORY_CAPACITY {
        history.remove(0);
    }
    history.push(value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_history_is_bounded_and_fps_is_updated() {
        let mut stats = PerformanceStats::new();

        for _ in 0..HISTORY_CAPACITY + 5 {
            stats.record_frame_time(Duration::from_millis(16));
        }

        assert_eq!(stats.frame_times_ms.len(), HISTORY_CAPACITY);
        assert!((stats.smoothed_fps - 62.5).abs() < 0.1);
    }
}
