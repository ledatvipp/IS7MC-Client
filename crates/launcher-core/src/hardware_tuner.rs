//! Real host hardware detection and generous ("headroom-first") Minecraft AI tuner.

use launcher_contracts::{
    AiTuneRecommendation, Engine, GpuTier, GraphicsPreset, HardwareProfile, ProfilePatch,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct CimHardwareOutput {
    #[serde(default)]
    cpu: Option<CimCpu>,
    #[serde(default)]
    gpus: Vec<CimGpu>,
}

#[derive(Debug, Deserialize)]
struct CimCpu {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    cores: Option<u32>,
    #[serde(default)]
    logical: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct CimGpu {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    vram_bytes: Option<u64>,
}

#[cfg(windows)]
fn detect_total_ram_mib() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        dwMemoryLoad: 0,
        ullTotalPhys: 0,
        ullAvailPhys: 0,
        ullTotalPageFile: 0,
        ullAvailPageFile: 0,
        ullTotalVirtual: 0,
        ullAvailVirtual: 0,
        ullAvailExtendedVirtual: 0,
    };
    // # Safety: `status.dwLength` is initialized to `size_of::<MEMORYSTATUSEX>()` and `status` is a valid mutable stack struct.
    #[allow(unsafe_code)]
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok != 0 && status.ullTotalPhys > 0 {
        status.ullTotalPhys / (1024 * 1024)
    } else {
        8192
    }
}

#[cfg(not(windows))]
fn detect_total_ram_mib() -> u64 {
    8192
}

/// Prefer discrete GPUs (NVIDIA / AMD RX / Intel Arc discrete) over integrated adapters when multiple exist.
fn gpu_preference_score(name: &str, vram_mib: Option<u64>) -> (u8, u64) {
    let lower = name.to_ascii_lowercase();
    let is_virtual = lower.contains("microsoft basic")
        || lower.contains("virtual")
        || lower.contains("parsec")
        || lower.contains("rdp")
        || lower.contains("idd");
    if is_virtual {
        return (0, 0);
    }
    let is_discrete = lower.contains("nvidia")
        || lower.contains("geforce")
        || lower.contains("rtx")
        || lower.contains("gtx")
        || lower.contains("radeon rx")
        || lower.contains("radeon pro")
        || lower.contains("arc a")
        || lower.contains("arc b");
    let rank = if is_discrete { 2 } else { 1 };
    (rank, vram_mib.unwrap_or(0))
}

pub fn classify_gpu(gpu_name: &str, vram_mib: Option<u64>) -> GpuTier {
    let lower = gpu_name
        .to_ascii_lowercase()
        .replace("(r)", "")
        .replace("(tm)", "");
    let vram = vram_mib.unwrap_or(0);

    // High-tier discrete GPUs
    let high_tokens = [
        "rtx 3060", "rtx 3070", "rtx 3080", "rtx 3090", "rtx 40", "rtx 50", "rtx 2080", "rtx 2070",
        "rx 67", "rx 68", "rx 69", "rx 77", "rx 78", "rx 79", "rx 90", "arc b580", "arc b570",
    ];
    if high_tokens.iter().any(|tok| lower.contains(tok)) {
        return GpuTier::DedicatedHigh;
    }

    // Mid-tier discrete GPUs
    let mid_tokens = [
        "nvidia",
        "geforce",
        "rtx 2060",
        "rtx 3050",
        "gtx 16",
        "gtx 10",
        "radeon rx",
        "rx 5",
        "rx 65",
        "rx 66",
        "rx 76",
        "arc a3",
        "arc a5",
        "arc a7",
        "radeon pro",
        "quadro",
    ];
    if mid_tokens.iter().any(|tok| lower.contains(tok)) {
        return if vram >= 8192 {
            GpuTier::DedicatedHigh
        } else {
            GpuTier::DedicatedMid
        };
    }

    // Modern integrated GPUs
    let modern_igpu_tokens = [
        "iris xe",
        "iris plus",
        "intel(r) arc",
        "intel arc",
        "radeon 680m",
        "radeon 780m",
        "radeon 760m",
        "radeon 890m",
        "radeon 880m",
        "radeon(tm) graphics",
        "vega",
    ];
    if modern_igpu_tokens.iter().any(|tok| lower.contains(tok)) {
        return GpuTier::IntegratedModern;
    }

    if lower.contains("intel") || lower.contains("uhd") || lower.contains("hd graphics") {
        return GpuTier::IntegratedLow;
    }

    if vram >= 8192 {
        GpuTier::DedicatedHigh
    } else if vram >= 3072 {
        GpuTier::DedicatedMid
    } else if lower.is_empty() || lower == "unknown gpu" {
        GpuTier::Unknown
    } else {
        GpuTier::IntegratedLow
    }
}

#[cfg(windows)]
async fn query_cim_hardware() -> Option<CimHardwareOutput> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$c = Get-CimInstance Win32_Processor | Select-Object -First 1 Name, NumberOfCores, NumberOfLogicalProcessors
$gs = @(Get-CimInstance Win32_VideoController | ForEach-Object {
  [pscustomobject]@{
    name = [string]$_.Name
    vram_bytes = if ($_.AdapterRAM -and $_.AdapterRAM -gt 0) { [uint64]$_.AdapterRAM } else { $null }
  }
})
$out = [pscustomobject]@{
  cpu = if ($c) { [pscustomobject]@{ name = [string]$c.Name; cores = [uint32]$c.NumberOfCores; logical = [uint32]$c.NumberOfLogicalProcessors } } else { $null }
  gpus = $gs
}
$out | ConvertTo-Json -Compress -Depth 4
"#;

    let fut = tokio::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let output = tokio::time::timeout(std::time::Duration::from_millis(2500), fut)
        .await
        .ok()?
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    serde_json::from_str::<CimHardwareOutput>(trimmed).ok()
}

#[cfg(not(windows))]
async fn query_cim_hardware() -> Option<CimHardwareOutput> {
    None
}

pub async fn detect_hardware_profile() -> HardwareProfile {
    let total_ram_mib = detect_total_ram_mib();
    let default_logical = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(4);

    let cim = query_cim_hardware().await;
    let (cpu_name, cpu_cores, cpu_logical) = match cim.as_ref().and_then(|c| c.cpu.as_ref()) {
        Some(cpu) => (
            cpu.name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Unknown CPU")
                .to_string(),
            cpu.cores.unwrap_or(default_logical.max(2) / 2),
            cpu.logical.unwrap_or(default_logical),
        ),
        None => (
            "Unknown CPU".to_string(),
            default_logical.max(2) / 2,
            default_logical,
        ),
    };

    let best_gpu = cim.and_then(|c| {
        c.gpus
            .into_iter()
            .filter_map(|g| {
                let name = g.name?.trim().to_string();
                if name.is_empty() {
                    return None;
                }
                let vram_mib = g.vram_bytes.map(|b| b / (1024 * 1024));
                Some((name, vram_mib))
            })
            .max_by_key(|(name, vram)| gpu_preference_score(name, *vram))
    });

    let (gpu_name, gpu_vram_mib) = best_gpu.unwrap_or_else(|| ("Unknown GPU".to_string(), None));
    let gpu_tier = classify_gpu(&gpu_name, gpu_vram_mib);

    HardwareProfile {
        cpu_name,
        cpu_cores,
        cpu_logical,
        total_ram_mib,
        gpu_name,
        gpu_vram_mib,
        gpu_tier,
    }
}

/// Computes generous, non-cramped Minecraft settings based on real hardware specs.
pub fn compute_generous_recommendation(
    hw: &HardwareProfile,
    engine: Engine,
) -> AiTuneRecommendation {
    let ram_gib = (hw.total_ram_mib as f64 / 1024.0).round() as u64;

    let (
        graphics,
        render_distance,
        max_fps,
        ram_mib,
        jvm_preset,
        tier_vi,
        tier_en,
        note_vi,
        note_en,
    ) = match hw.gpu_tier {
        GpuTier::DedicatedHigh => {
            let rd = if hw.total_ram_mib >= 30_000 { 24 } else { 20 };
            let ram = if hw.total_ram_mib >= 30_000 {
                8192
            } else if hw.total_ram_mib >= 15_000 {
                6144
            } else {
                4096
            };
            (
                GraphicsPreset::High,
                rd,
                0,
                ram,
                "high-throughput",
                "Hiệu năng cao (GPU rời mạnh)",
                "High Performance (Discrete GPU)",
                "GPU rời mạnh cho phép giữ đồ họa Cao, tầm nhìn xa và mở khóa FPS tối đa.",
                "Strong discrete GPU keeps High graphics, long view distance, and unlocked FPS.",
            )
        }
        GpuTier::DedicatedMid => {
            let ram = if hw.total_ram_mib >= 15_000 {
                6144
            } else {
                4096
            };
            (
                GraphicsPreset::High,
                16,
                144,
                ram,
                "balanced",
                "Cận cao (GPU rời phổ thông)",
                "Upper Mid (Mainstream Discrete GPU)",
                "Nới rộng tầm nhìn lên 16 chunks và 144 FPS để tận dụng GPU rời mà vẫn dư tải.",
                "Generous 16-chunk view distance and 144 FPS with comfortable thermal headroom.",
            )
        }
        GpuTier::IntegratedModern => {
            let gfx = if hw.total_ram_mib >= 14_000 && hw.cpu_logical >= 8 {
                GraphicsPreset::High
            } else {
                GraphicsPreset::Balanced
            };
            let ram = if hw.total_ram_mib >= 24_000 {
                6144
            } else if hw.total_ram_mib >= 12_000 {
                4096
            } else {
                3072
            };
            (
                    gfx,
                    14,
                    120,
                    ram,
                    "balanced",
                    "Cân bằng rộng (iGPU thế hệ mới)",
                    "Generous Balanced (Modern iGPU)",
                    "Giữ hình ảnh đẹp (không ép xuống Thấp) và nới tầm nhìn lên 14 chunks cho trải nghiệm mượt.",
                    "Preserves rich visuals (no harsh downgrade) with a generous 14-chunk render distance.",
                )
        }
        GpuTier::IntegratedLow | GpuTier::Unknown => {
            let gfx = if hw.total_ram_mib < 6144 {
                GraphicsPreset::Low
            } else {
                GraphicsPreset::Balanced
            };
            let rd = if hw.total_ram_mib >= 8192 { 10 } else { 8 };
            let fps = if hw.cpu_logical >= 8 { 120 } else { 60 };
            let ram = if hw.total_ram_mib >= 14_000 {
                4096
            } else if hw.total_ram_mib >= 7500 {
                3072
            } else {
                2048
            };
            let jvm = if hw.total_ram_mib <= 8192 {
                "low-memory"
            } else {
                "balanced"
            };
            (
                    gfx,
                    rd,
                    fps,
                    ram,
                    jvm,
                    "Tiết kiệm hợp lý (Cấu hình cơ bản)",
                    "Gentle Baseline (Entry Hardware)",
                    "Tinh chỉnh nhẹ nhàng nhưng vẫn giữ tầm nhìn và độ nét đủ đẹp, tránh bóp quá sát.",
                    "Gentle tuning keeping visuals readable and comfortable without overly cramped limits.",
                )
        }
    };

    let gfx_vi = match graphics {
        GraphicsPreset::High => "Cao",
        GraphicsPreset::Balanced => "Cân bằng",
        GraphicsPreset::Low => "Thấp",
        GraphicsPreset::Auto => "Tự động",
    };
    let fps_vi = if max_fps == 0 {
        "Không giới hạn".to_string()
    } else {
        format!("{max_fps} FPS")
    };
    let fps_en = if max_fps == 0 {
        "Unlimited".to_string()
    } else {
        format!("{max_fps} FPS")
    };

    let mut rationale_vi = vec![
        format!(
            "Phát hiện CPU {} ({} nhân / {} luồng) và {} GiB RAM.",
            hw.cpu_name, hw.cpu_cores, hw.cpu_logical, ram_gib
        ),
        format!("GPU: {} — {}.", hw.gpu_name, note_vi),
        format!(
            "Đề xuất nới rộng: Đồ họa {}, tầm nhìn {} chunks, giới hạn {}, cấp {} GB RAM để vừa đẹp vừa ổn định.",
            gfx_vi,
            render_distance,
            fps_vi,
            ram_mib / 1024
        ),
    ];
    let mut rationale_en = vec![
        format!(
            "Detected CPU {} ({}C / {}T) with {} GiB RAM.",
            hw.cpu_name, hw.cpu_cores, hw.cpu_logical, ram_gib
        ),
        format!("GPU: {} — {}", hw.gpu_name, note_en),
        format!(
            "Generous profile: {:?} graphics, {} chunks, {}, {} GB RAM for rich quality with headroom.",
            graphics,
            render_distance,
            fps_en,
            ram_mib / 1024
        ),
    ];

    if engine == Engine::Native {
        rationale_vi.push("Chế độ Native (Horizon Rust) không cần JVM preset.".to_string());
        rationale_en.push("Native (Horizon Rust) ignores JVM preset settings.".to_string());
    }

    AiTuneRecommendation {
        hardware: hw.clone(),
        recommended: ProfilePatch {
            graphics_preset: Some(graphics),
            render_distance: Some(render_distance),
            max_fps: Some(max_fps),
            ram_mib: Some(Some(ram_mib)),
            gpu_backend: Some("auto".to_string()),
            jvm_preset: if engine == Engine::Classic {
                Some(jvm_preset.to_string())
            } else {
                None
            },
            ..Default::default()
        },
        tier_label_vi: tier_vi.to_string(),
        tier_label_en: tier_en.to_string(),
        rationale_vi,
        rationale_en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iris_xe_16gb_gets_generous_settings() {
        let hw = HardwareProfile {
            cpu_name: "13th Gen Intel Core i7-1355U".to_string(),
            cpu_cores: 10,
            cpu_logical: 12,
            total_ram_mib: 16_027,
            gpu_name: "Intel(R) Iris(R) Xe Graphics".to_string(),
            gpu_vram_mib: Some(1024),
            gpu_tier: classify_gpu("Intel(R) Iris(R) Xe Graphics", Some(1024)),
        };
        assert_eq!(hw.gpu_tier, GpuTier::IntegratedModern);
        let rec = compute_generous_recommendation(&hw, Engine::Classic);
        assert_eq!(rec.recommended.graphics_preset, Some(GraphicsPreset::High));
        assert_eq!(rec.recommended.render_distance, Some(14));
        assert_eq!(rec.recommended.max_fps, Some(120));
        assert_eq!(rec.recommended.ram_mib, Some(Some(4096)));
        assert_eq!(rec.recommended.jvm_preset.as_deref(), Some("balanced"));
    }

    #[test]
    fn dedicated_high_32gb_unlocks_fps_and_long_distance() {
        let hw = HardwareProfile {
            cpu_name: "Ryzen 7 7800X3D".to_string(),
            cpu_cores: 8,
            cpu_logical: 16,
            total_ram_mib: 32_768,
            gpu_name: "NVIDIA GeForce RTX 4070".to_string(),
            gpu_vram_mib: Some(12_288),
            gpu_tier: classify_gpu("NVIDIA GeForce RTX 4070", Some(12_288)),
        };
        assert_eq!(hw.gpu_tier, GpuTier::DedicatedHigh);
        let rec = compute_generous_recommendation(&hw, Engine::Classic);
        assert_eq!(rec.recommended.graphics_preset, Some(GraphicsPreset::High));
        assert_eq!(rec.recommended.render_distance, Some(24));
        assert_eq!(rec.recommended.max_fps, Some(0));
        assert_eq!(rec.recommended.ram_mib, Some(Some(8192)));
    }

    #[test]
    fn dedicated_mid_16gb_recommends_high_16_chunks() {
        let hw = HardwareProfile {
            cpu_name: "Core i5-12400F".to_string(),
            cpu_cores: 6,
            cpu_logical: 12,
            total_ram_mib: 16_384,
            gpu_name: "NVIDIA GeForce RTX 3050".to_string(),
            gpu_vram_mib: Some(8192),
            gpu_tier: classify_gpu("NVIDIA GeForce RTX 3050", Some(4096)),
        };
        assert_eq!(hw.gpu_tier, GpuTier::DedicatedMid);
        let rec = compute_generous_recommendation(&hw, Engine::Classic);
        assert_eq!(rec.recommended.graphics_preset, Some(GraphicsPreset::High));
        assert_eq!(rec.recommended.render_distance, Some(16));
        assert_eq!(rec.recommended.max_fps, Some(144));
        assert_eq!(rec.recommended.ram_mib, Some(Some(6144)));
    }

    #[test]
    fn integrated_low_8gb_stays_balanced_and_safe() {
        let hw = HardwareProfile {
            cpu_name: "Intel Core i3-10100".to_string(),
            cpu_cores: 4,
            cpu_logical: 8,
            total_ram_mib: 8192,
            gpu_name: "Intel(R) UHD Graphics 630".to_string(),
            gpu_vram_mib: None,
            gpu_tier: classify_gpu("Intel(R) UHD Graphics 630", None),
        };
        assert_eq!(hw.gpu_tier, GpuTier::IntegratedLow);
        let rec = compute_generous_recommendation(&hw, Engine::Native);
        assert_eq!(
            rec.recommended.graphics_preset,
            Some(GraphicsPreset::Balanced)
        );
        assert_eq!(rec.recommended.render_distance, Some(10));
        assert_eq!(rec.recommended.ram_mib, Some(Some(3072)));
        assert_eq!(rec.recommended.jvm_preset, None);
    }
}
