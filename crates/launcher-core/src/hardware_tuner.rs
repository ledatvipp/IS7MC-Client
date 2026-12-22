//! Real host hardware detection and generous ("headroom-first") Minecraft AI tuner v2.

use launcher_contracts::{
    AiPresetOption, AiTuneRecommendation, Engine, GpuTier, GraphicsPreset, HardwareProfile,
    ProfilePatch,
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
    #[serde(default)]
    max_mhz: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct CimGpu {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    vram_bytes: Option<u64>,
    #[serde(default)]
    driver_version: Option<String>,
    #[serde(default)]
    refresh_hz: Option<u32>,
}

#[cfg(windows)]
fn detect_ram_mib() -> (u64, Option<u64>) {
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
        let total = status.ullTotalPhys / (1024 * 1024);
        let avail = status.ullAvailPhys / (1024 * 1024);
        (total, Some(avail))
    } else {
        (8192, None)
    }
}

#[cfg(target_os = "linux")]
fn detect_ram_mib() -> (u64, Option<u64>) {
    let Ok(raw) = std::fs::read_to_string("/proc/meminfo") else {
        return (8192, None);
    };
    let mut total_kib = None;
    let mut avail_kib = None;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kib = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kib = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        }
    }
    let total_mib = total_kib.map(|k| k / 1024).unwrap_or(8192);
    let avail_mib = avail_kib.map(|k| k / 1024);
    (total_mib, avail_mib)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn detect_ram_mib() -> (u64, Option<u64>) {
    (8192, None)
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

    let high_tokens = [
        "rtx 3060", "rtx 3070", "rtx 3080", "rtx 3090", "rtx 40", "rtx 50", "rtx 2080", "rtx 2070",
        "rx 67", "rx 68", "rx 69", "rx 77", "rx 78", "rx 79", "rx 90", "arc b580", "arc b570",
    ];
    if high_tokens.iter().any(|tok| lower.contains(tok)) {
        return GpuTier::DedicatedHigh;
    }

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

    let modern_igpu_tokens = [
        "iris xe",
        "iris plus",
        "intel arc",
        "radeon 680m",
        "radeon 780m",
        "radeon 760m",
        "radeon 890m",
        "radeon 880m",
        "radeon graphics",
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
$c = Get-CimInstance Win32_Processor | Select-Object -First 1 Name, NumberOfCores, NumberOfLogicalProcessors, MaxClockSpeed
$gs = @(Get-CimInstance Win32_VideoController | ForEach-Object {
  [pscustomobject]@{
    name = [string]$_.Name
    vram_bytes = if ($_.AdapterRAM -and $_.AdapterRAM -gt 0) { [uint64]$_.AdapterRAM } else { $null }
    driver_version = if ($_.DriverVersion) { [string]$_.DriverVersion } else { $null }
    refresh_hz = if ($_.CurrentRefreshRate -and $_.CurrentRefreshRate -gt 0) { [uint32]$_.CurrentRefreshRate } else { $null }
  }
})
$out = [pscustomobject]@{
  cpu = if ($c) { [pscustomobject]@{ name = [string]$c.Name; cores = [uint32]$c.NumberOfCores; logical = [uint32]$c.NumberOfLogicalProcessors; max_mhz = if ($c.MaxClockSpeed) { [uint32]$c.MaxClockSpeed } else { $null } } } else { $null }
  gpus = $gs
}
$out | ConvertTo-Json -Compress -Depth 4
"#;

    let fut = tokio::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .stdin(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let output = tokio::time::timeout(std::time::Duration::from_millis(2600), fut)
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

/// Returns a process-wide cached hardware profile so launch-time GPU routing adds 0ms repeat overhead.
pub async fn cached_hardware_profile() -> HardwareProfile {
    static CACHED_HW: tokio::sync::OnceCell<HardwareProfile> = tokio::sync::OnceCell::const_new();
    CACHED_HW.get_or_init(detect_hardware_profile).await.clone()
}

pub async fn detect_hardware_profile() -> HardwareProfile {
    let (total_ram_mib, available_ram_mib) = detect_ram_mib();
    let default_logical = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(4);

    let cim = query_cim_hardware().await;
    let (cpu_name, cpu_cores, cpu_logical, cpu_max_mhz) =
        match cim.as_ref().and_then(|c| c.cpu.as_ref()) {
            Some(cpu) => (
                cpu.name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Unknown CPU")
                    .to_string(),
                cpu.cores.unwrap_or(default_logical.max(2) / 2),
                cpu.logical.unwrap_or(default_logical),
                cpu.max_mhz,
            ),
            None => (
                "Unknown CPU".to_string(),
                default_logical.max(2) / 2,
                default_logical,
                None,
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
                Some((name, vram_mib, g.driver_version, g.refresh_hz))
            })
            .max_by_key(|(name, vram, _, _)| gpu_preference_score(name, *vram))
    });

    let (gpu_name, gpu_vram_mib, gpu_driver_version, display_refresh_hz) =
        best_gpu.unwrap_or_else(|| ("Unknown GPU".to_string(), None, None, None));
    let gpu_tier = classify_gpu(&gpu_name, gpu_vram_mib);

    HardwareProfile {
        cpu_name,
        cpu_cores,
        cpu_logical,
        total_ram_mib,
        available_ram_mib,
        cpu_max_mhz,
        gpu_name,
        gpu_vram_mib,
        gpu_driver_version,
        display_refresh_hz,
        gpu_tier,
    }
}

fn compute_scores(hw: &HardwareProfile) -> (u8, u8, u8) {
    let base_cpu = (hw.cpu_logical * 5).clamp(24, 72) as u16;
    let mhz_bonus = hw
        .cpu_max_mhz
        .map(|m| ((m.saturating_sub(1500)) / 100).min(24) as u16)
        .unwrap_or(10);
    let cpu_score = (base_cpu + mhz_bonus).min(98) as u8;

    let gpu_score = match hw.gpu_tier {
        GpuTier::DedicatedHigh => 94,
        GpuTier::DedicatedMid => 76,
        GpuTier::IntegratedModern => 60,
        GpuTier::IntegratedLow => 38,
        GpuTier::Unknown => 45,
    };

    let ram_score = if hw.total_ram_mib >= 30_000 {
        96
    } else if hw.total_ram_mib >= 22_000 {
        86
    } else if hw.total_ram_mib >= 14_000 {
        76
    } else if hw.total_ram_mib >= 7500 {
        54
    } else {
        32
    };

    (cpu_score, gpu_score, ram_score)
}

fn snap_fps_target(raw: u32, refresh_hz: Option<u32>) -> u32 {
    if raw == 0 {
        return 0;
    }
    match refresh_hz {
        Some(hz) if hz >= 144 => 144,
        Some(hz) if hz >= 120 => raw.max(120),
        _ => raw,
    }
}

/// Computes generous, non-cramped Minecraft settings + 3 tailored presets from real hardware.
pub fn compute_generous_recommendation(
    hw: &HardwareProfile,
    engine: Engine,
) -> AiTuneRecommendation {
    let ram_gib = (hw.total_ram_mib as f64 / 1024.0).round() as u64;
    let (cpu_score, gpu_score, ram_score) = compute_scores(hw);

    let (bal_gfx, bal_rd, bal_fps, bal_ram, bal_jvm, tier_vi, tier_en, note_vi, note_en) = match hw
        .gpu_tier
    {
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
                snap_fps_target(144, hw.display_refresh_hz),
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
                snap_fps_target(120, hw.display_refresh_hz),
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

    let (bottleneck_vi, bottleneck_en) = if gpu_score <= cpu_score && gpu_score <= ram_score {
        (
            format!("Điểm giới hạn chính: GPU ({}) — ưu tiên giữ đồ họa đẹp nhưng tránh ép tầm nhìn quá cực đoan.", hw.gpu_name),
            format!("Primary limiter: GPU ({}) — keeps rich visuals while avoiding extreme view distances.", hw.gpu_name),
        )
    } else if ram_score <= cpu_score {
        (
            format!("Điểm giới hạn chính: RAM ({ram_gib} GiB) — giữ mức heap an toàn để Windows không tràn bộ nhớ."),
            format!("Primary limiter: RAM ({ram_gib} GiB) — keeps safe JVM heap headroom for Windows."),
        )
    } else {
        (
            format!(
                "Điểm giới hạn chính: CPU ({} luồng) — tối ưu GC và FPS mục tiêu ổn định.",
                hw.cpu_logical
            ),
            format!(
                "Primary limiter: CPU ({} threads) — balances GC pacing and stable frame times.",
                hw.cpu_logical
            ),
        )
    };

    let jvm_for = |preset: &str| {
        if engine == Engine::Classic {
            Some(preset.to_string())
        } else {
            None
        }
    };

    let recommended_gpu_backend = if engine == Engine::Native
        && cfg!(windows)
        && native_adapter::should_prefer_dx12_for_windows_gpu(&hw.gpu_name)
    {
        "dx12"
    } else {
        "auto"
    };

    let balanced_patch = ProfilePatch {
        graphics_preset: Some(bal_gfx),
        render_distance: Some(bal_rd),
        max_fps: Some(bal_fps),
        ram_mib: Some(Some(bal_ram)),
        gpu_backend: Some(recommended_gpu_backend.to_string()),
        jvm_preset: jvm_for(bal_jvm),
        ..Default::default()
    };

    let quality_rd = (bal_rd + 4).min(match hw.gpu_tier {
        GpuTier::DedicatedHigh => 28,
        GpuTier::DedicatedMid => 20,
        GpuTier::IntegratedModern => 18,
        _ => 12,
    });
    let quality_ram = if hw.total_ram_mib >= 22_000 {
        bal_ram.max(6144)
    } else if hw.total_ram_mib >= 14_000 {
        bal_ram.max(4096)
    } else {
        bal_ram
    };
    let quality_patch = ProfilePatch {
        graphics_preset: Some(GraphicsPreset::High),
        render_distance: Some(quality_rd),
        max_fps: Some(if hw.gpu_tier == GpuTier::DedicatedHigh {
            0
        } else {
            120
        }),
        ram_mib: Some(Some(quality_ram)),
        gpu_backend: Some(recommended_gpu_backend.to_string()),
        jvm_preset: jvm_for("balanced"),
        ..Default::default()
    };

    let pvp_gfx = if hw.total_ram_mib < 6144 {
        GraphicsPreset::Low
    } else {
        GraphicsPreset::Balanced
    };
    let pvp_rd = if hw.total_ram_mib >= 14_000 { 12 } else { 10 };
    let pvp_fps = if matches!(hw.gpu_tier, GpuTier::DedicatedHigh | GpuTier::DedicatedMid) {
        0
    } else {
        144
    };
    let pvp_jvm = if hw.total_ram_mib >= 12_000 {
        "high-throughput"
    } else {
        "balanced"
    };
    let pvp_patch = ProfilePatch {
        graphics_preset: Some(pvp_gfx),
        render_distance: Some(pvp_rd),
        max_fps: Some(pvp_fps),
        ram_mib: Some(Some(bal_ram)),
        gpu_backend: Some(recommended_gpu_backend.to_string()),
        jvm_preset: jvm_for(pvp_jvm),
        ..Default::default()
    };

    let presets = vec![
        AiPresetOption {
            id: "balanced-generous".to_string(),
            label_vi: "Đẹp & Mượt (Khuyên dùng)".to_string(),
            label_en: "Balanced & Rich (Recommended)".to_string(),
            desc_vi: "Cân bằng rộng rãi, giữ hình ảnh sắc nét và dư tải nhiệt.".to_string(),
            desc_en: "Generous headroom with crisp visuals and stable thermals.".to_string(),
            patch: balanced_patch.clone(),
        },
        AiPresetOption {
            id: "max-quality".to_string(),
            label_vi: "Tối đa Chất lượng".to_string(),
            label_en: "Max Visuals".to_string(),
            desc_vi: "Đẩy xa tầm nhìn để ngắm cảnh sảnh IS7MC & cụm Tu Tiên.".to_string(),
            desc_en: "Extended view distance for scenic hubs and Cultivation builds.".to_string(),
            patch: quality_patch,
        },
        AiPresetOption {
            id: "pvp-fps".to_string(),
            label_vi: "Ưu tiên FPS (PvP / Boss)".to_string(),
            label_en: "High FPS (PvP / Boss)".to_string(),
            desc_vi: "Tăng trần FPS & tối ưu GC mượt khi giao tranh đông người.".to_string(),
            desc_en: "Raises FPS headroom and GC pacing for crowded PvP/boss fights.".to_string(),
            patch: pvp_patch,
        },
    ];

    let gfx_vi = match bal_gfx {
        GraphicsPreset::High => "Cao",
        GraphicsPreset::Balanced => "Cân bằng",
        GraphicsPreset::Low => "Thấp",
        GraphicsPreset::Auto => "Tự động",
    };
    let fps_vi = if bal_fps == 0 {
        "Không giới hạn".to_string()
    } else {
        format!("{bal_fps} FPS")
    };
    let fps_en = if bal_fps == 0 {
        "Unlimited".to_string()
    } else {
        format!("{bal_fps} FPS")
    };

    let mut rationale_vi = vec![
        format!(
            "Phát hiện CPU {} ({} nhân / {} luồng) và {} GiB RAM{}.",
            hw.cpu_name,
            hw.cpu_cores,
            hw.cpu_logical,
            ram_gib,
            hw.available_ram_mib
                .map(|a| format!(" (còn trống ~{} GiB)", (a as f64 / 1024.0).round() as u64))
                .unwrap_or_default()
        ),
        format!("GPU: {} — {}.", hw.gpu_name, note_vi),
        format!(
            "Đề xuất nới rộng: Đồ họa {}, tầm nhìn {} chunks, giới hạn {}, cấp {} GB RAM để vừa đẹp vừa ổn định.",
            gfx_vi,
            bal_rd,
            fps_vi,
            bal_ram / 1024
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
            bal_gfx,
            bal_rd,
            fps_en,
            bal_ram / 1024
        ),
    ];

    if let Some(hz) = hw.display_refresh_hz {
        rationale_vi.push(format!("Màn hình hiện tại: {hz} Hz."));
        rationale_en.push(format!("Current display refresh: {hz} Hz."));
    }
    if engine == Engine::Native {
        rationale_vi.push("Chế độ Native (Horizon Rust) không cần JVM preset.".to_string());
        rationale_en.push("Native (Horizon Rust) ignores JVM preset settings.".to_string());
    }

    AiTuneRecommendation {
        hardware: hw.clone(),
        recommended: balanced_patch,
        tier_label_vi: tier_vi.to_string(),
        tier_label_en: tier_en.to_string(),
        rationale_vi,
        rationale_en,
        cpu_score,
        gpu_score,
        ram_score,
        bottleneck_vi,
        bottleneck_en,
        presets,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_hw(
        cpu: &str,
        c: u32,
        t: u32,
        ram_mib: u64,
        gpu: &str,
        vram: Option<u64>,
    ) -> HardwareProfile {
        HardwareProfile {
            cpu_name: cpu.to_string(),
            cpu_cores: c,
            cpu_logical: t,
            total_ram_mib: ram_mib,
            available_ram_mib: Some(ram_mib / 2),
            cpu_max_mhz: Some(3200),
            gpu_name: gpu.to_string(),
            gpu_vram_mib: vram,
            gpu_driver_version: Some("32.0.101.7076".to_string()),
            display_refresh_hz: Some(60),
            gpu_tier: classify_gpu(gpu, vram),
        }
    }

    #[test]
    fn iris_xe_16gb_gets_generous_settings_and_three_presets() {
        let hw = sample_hw(
            "13th Gen Intel Core i7-1355U",
            10,
            12,
            16_027,
            "Intel(R) Iris(R) Xe Graphics",
            Some(2048),
        );
        assert_eq!(hw.gpu_tier, GpuTier::IntegratedModern);
        let rec = compute_generous_recommendation(&hw, Engine::Classic);
        assert_eq!(rec.recommended.graphics_preset, Some(GraphicsPreset::High));
        assert_eq!(rec.recommended.render_distance, Some(14));
        assert_eq!(rec.recommended.max_fps, Some(120));
        assert_eq!(rec.recommended.ram_mib, Some(Some(4096)));
        assert_eq!(rec.presets.len(), 3);
        assert_eq!(rec.presets[1].patch.render_distance, Some(18));
        assert_eq!(rec.presets[2].patch.max_fps, Some(144));
        assert!(rec.gpu_score < rec.cpu_score);
        assert!(rec.bottleneck_vi.contains("GPU"));
    }

    #[test]
    fn dedicated_high_32gb_unlocks_fps_and_long_distance() {
        let hw = sample_hw(
            "Ryzen 7 7800X3D",
            8,
            16,
            32_768,
            "NVIDIA GeForce RTX 4070",
            Some(12_288),
        );
        assert_eq!(hw.gpu_tier, GpuTier::DedicatedHigh);
        let rec = compute_generous_recommendation(&hw, Engine::Classic);
        assert_eq!(rec.recommended.graphics_preset, Some(GraphicsPreset::High));
        assert_eq!(rec.recommended.render_distance, Some(24));
        assert_eq!(rec.recommended.max_fps, Some(0));
        assert_eq!(rec.recommended.ram_mib, Some(Some(8192)));
        assert_eq!(rec.presets[1].patch.render_distance, Some(28));
    }

    #[test]
    fn dedicated_mid_16gb_recommends_high_16_chunks() {
        let hw = sample_hw(
            "Core i5-12400F",
            6,
            12,
            16_384,
            "NVIDIA GeForce RTX 3050",
            Some(4096),
        );
        assert_eq!(hw.gpu_tier, GpuTier::DedicatedMid);
        let rec = compute_generous_recommendation(&hw, Engine::Classic);
        assert_eq!(rec.recommended.graphics_preset, Some(GraphicsPreset::High));
        assert_eq!(rec.recommended.render_distance, Some(16));
        assert_eq!(rec.recommended.max_fps, Some(144));
        assert_eq!(rec.recommended.ram_mib, Some(Some(6144)));
    }

    #[test]
    fn integrated_low_8gb_stays_balanced_and_safe() {
        let hw = sample_hw(
            "Intel Core i3-10100",
            4,
            8,
            8192,
            "Intel(R) UHD Graphics 630",
            None,
        );
        assert_eq!(hw.gpu_tier, GpuTier::IntegratedLow);
        let rec = compute_generous_recommendation(&hw, Engine::Native);
        assert_eq!(
            rec.recommended.graphics_preset,
            Some(GraphicsPreset::Balanced)
        );
        assert_eq!(rec.recommended.render_distance, Some(10));
        assert_eq!(rec.recommended.ram_mib, Some(Some(3072)));
        assert_eq!(rec.recommended.jvm_preset, None);
        if cfg!(windows) {
            assert_eq!(rec.recommended.gpu_backend.as_deref(), Some("dx12"));
        } else {
            assert_eq!(rec.recommended.gpu_backend.as_deref(), Some("auto"));
        }
    }
}
