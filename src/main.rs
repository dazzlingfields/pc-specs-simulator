use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Vendor {
    Nvidia,
    Amd,
    Intel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Resolution {
    Fhd1080p,
    Qhd1440p,
    Uhd4k,
}

impl Resolution {
    fn label(self) -> &'static str {
        match self {
            Resolution::Fhd1080p => "1080p",
            Resolution::Qhd1440p => "1440p",
            Resolution::Uhd4k => "4K",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quality {
    Medium,
    High,
    Ultra,
}

impl Quality {
    fn label(self) -> &'static str {
        match self {
            Quality::Medium => "Medium",
            Quality::High => "High",
            Quality::Ultra => "Ultra",
        }
    }

    fn multiplier(self) -> f64 {
        match self {
            Quality::Medium => 1.28,
            Quality::High => 1.12,
            Quality::Ultra => 1.00,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Upscaling {
    Native,
    Quality,
    FrameGen,
}

impl Upscaling {
    fn label(self) -> &'static str {
        match self {
            Upscaling::Native => "Native",
            Upscaling::Quality => "DLSS/FSR Quality",
            Upscaling::FrameGen => "Upscale + Frame Gen",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Cpu {
    id: &'static str,
    name: &'static str,
    socket: &'static str,
    cores: &'static str,
    boost: &'static str,
    tdp: u32,
    peak_w: u32,
    price_nzd: u32,
    game_score: f64,
    st_score: f64,
    mt_score: f64,
}

#[derive(Clone, Copy, Debug)]
struct Gpu {
    id: &'static str,
    name: &'static str,
    vendor: Vendor,
    gen: u32,
    vram_gb: u32,
    mem_type: &'static str,
    tdp: u32,
    rec_psu: u32,
    price_nzd: u32,
    s1080: f64,
    s1440: f64,
    s4k: f64,
    rt_factor: f64,
    ai_score: f64,
}

#[derive(Clone, Copy, Debug)]
struct Ram {
    id: &'static str,
    name: &'static str,
    gb: u32,
    speed_factor: f64,
    price_nzd: u32,
}

#[derive(Clone, Copy, Debug)]
struct Ssd {
    id: &'static str,
    name: &'static str,
    read_mbs: u32,
    price_nzd: u32,
}

#[derive(Clone, Copy, Debug)]
struct PsuCooler {
    id: &'static str,
    name: &'static str,
    watts: u32,
    cooling_delta: i32,
    price_nzd: u32,
}

#[derive(Clone, Copy, Debug)]
struct GameProfile {
    id: &'static str,
    name: &'static str,
    genre: &'static str,
    base_1080: f64,
    base_1440: f64,
    base_4k: f64,
    cpu_weight: f64,
    rt_penalty: f64,
    vram_need: u32,
}

#[derive(Clone, Copy, Debug)]
struct BuildConfig {
    cpu_idx: usize,
    gpu_idx: usize,
    ram_idx: usize,
    ssd_idx: usize,
    psu_idx: usize,
    res: Resolution,
    qual: Quality,
    ray_tracing: bool,
    upscaling: Upscaling,
}

struct GameResult {
    name: &'static str,
    genre: &'static str,
    avg_fps: u32,
    one_pct_low: u32,
}

struct WorkloadResults {
    cb_single: u32,
    cb_multi: u32,
    video_export_sec: u32,
    blender_sec: u32,
    compile_sec: u32,
    llm_8b_toks: u32,
    llm_70b_status: &'static str,
    creator_score: u32,
}

struct SimulationResult {
    total_price_nzd: u32,
    overall_avg_fps: u32,
    games: Vec<GameResult>,
    workloads: WorkloadResults,
    idle_w: u32,
    gaming_w: u32,
    peak_w: u32,
    cpu_temp_c: i32,
    gpu_temp_c: i32,
    bottleneck_pct: i32,
    value_fps_per_100_nzd: f64,
}

const CPUS: &[Cpu] = &[
    Cpu { id: "9600xt",  name: "AMD Ryzen 5 9600XT",      socket: "AM5",     cores: "6C/12T",  boost: "5.4 GHz", tdp: 65,  peak_w: 88,  price_nzd: 390,  game_score: 82.0,  st_score: 88.0,  mt_score: 52.0 },
    Cpu { id: "7800x3d", name: "AMD Ryzen 7 7800X3D",     socket: "AM5",     cores: "8C/16T",  boost: "5.0 GHz", tdp: 120, peak_w: 85,  price_nzd: 746,  game_score: 93.0,  st_score: 82.0,  mt_score: 56.0 },
    Cpu { id: "9800x3d", name: "AMD Ryzen 7 9800X3D",     socket: "AM5",     cores: "8C/16T",  boost: "5.2 GHz", tdp: 120, peak_w: 120, price_nzd: 896,  game_score: 98.0,  st_score: 91.0,  mt_score: 65.0 },
    Cpu { id: "9850x3d", name: "AMD Ryzen 7 9850X3D",     socket: "AM5",     cores: "8C/16T",  boost: "5.6 GHz", tdp: 120, peak_w: 130, price_nzd: 919,  game_score: 100.0, st_score: 94.0,  mt_score: 68.0 },
    Cpu { id: "285k",    name: "Intel Core Ultra 9 285K", socket: "LGA1851", cores: "24C/24T", boost: "5.7 GHz", tdp: 125, peak_w: 250, price_nzd: 1099, game_score: 89.0,  st_score: 100.0, mt_score: 97.0 },
    Cpu { id: "9950x3d", name: "AMD Ryzen 9 9950X3D",     socket: "AM5",     cores: "16C/32T", boost: "5.7 GHz", tdp: 170, peak_w: 200, price_nzd: 1379, game_score: 97.0,  st_score: 95.0,  mt_score: 100.0 },
];

const GPUS: &[Gpu] = &[
    Gpu { id: "5060",    name: "NVIDIA GeForce RTX 5060",       vendor: Vendor::Nvidia, gen: 50, vram_gb: 8,  mem_type: "GDDR7",  tdp: 145, rec_psu: 550,  price_nzd: 649,   s1080: 44.0,  s1440: 35.0,  s4k: 24.0,  rt_factor: 0.74, ai_score: 42.0 },
    Gpu { id: "5060ti",  name: "NVIDIA GeForce RTX 5060 Ti",    vendor: Vendor::Nvidia, gen: 50, vram_gb: 16, mem_type: "GDDR7",  tdp: 180, rec_psu: 600,  price_nzd: 949,   s1080: 51.6,  s1440: 43.9,  s4k: 36.3,  rt_factor: 0.76, ai_score: 52.0 },
    Gpu { id: "5070",    name: "NVIDIA GeForce RTX 5070",       vendor: Vendor::Nvidia, gen: 50, vram_gb: 12, mem_type: "GDDR7",  tdp: 250, rec_psu: 650,  price_nzd: 1206,  s1080: 65.1,  s1440: 57.6,  s4k: 49.0,  rt_factor: 0.80, ai_score: 63.0 },
    Gpu { id: "9070xt",  name: "AMD Radeon RX 9070 XT",         vendor: Vendor::Amd,    gen: 90, vram_gb: 16, mem_type: "GDDR6",  tdp: 304, rec_psu: 750,  price_nzd: 1724,  s1080: 76.9,  s1440: 69.7,  s4k: 59.4,  rt_factor: 0.68, ai_score: 58.0 },
    Gpu { id: "5070ti",  name: "NVIDIA GeForce RTX 5070 Ti",    vendor: Vendor::Nvidia, gen: 50, vram_gb: 16, mem_type: "GDDR7",  tdp: 300, rec_psu: 750,  price_nzd: 2931,  s1080: 76.2,  s1440: 69.8,  s4k: 61.9,  rt_factor: 0.82, ai_score: 75.0 },
    Gpu { id: "7900xtx", name: "AMD Radeon RX 7900 XTX",        vendor: Vendor::Amd,    gen: 70, vram_gb: 24, mem_type: "GDDR6",  tdp: 355, rec_psu: 850,  price_nzd: 2199,  s1080: 79.3,  s1440: 73.1,  s4k: 63.7,  rt_factor: 0.58, ai_score: 66.0 },
    Gpu { id: "5080",    name: "NVIDIA GeForce RTX 5080",       vendor: Vendor::Nvidia, gen: 50, vram_gb: 16, mem_type: "GDDR7",  tdp: 360, rec_psu: 850,  price_nzd: 2599,  s1080: 81.9,  s1440: 76.7,  s4k: 69.8,  rt_factor: 0.84, ai_score: 84.0 },
    Gpu { id: "4090",    name: "NVIDIA GeForce RTX 4090",       vendor: Vendor::Nvidia, gen: 40, vram_gb: 24, mem_type: "GDDR6X", tdp: 450, rec_psu: 850,  price_nzd: 3699,  s1080: 90.1,  s1440: 85.7,  s4k: 80.4,  rt_factor: 0.85, ai_score: 92.0 },
    Gpu { id: "5090",    name: "NVIDIA GeForce RTX 5090",       vendor: Vendor::Nvidia, gen: 50, vram_gb: 32, mem_type: "GDDR7",  tdp: 575, rec_psu: 1000, price_nzd: 11000, s1080: 100.0, s1440: 100.0, s4k: 100.0, rt_factor: 0.88, ai_score: 100.0 },
];

const RAMS: &[Ram] = &[
    Ram { id: "16g", name: "16GB DDR5-5200 CL40", gb: 16, speed_factor: 0.94, price_nzd: 115 },
    Ram { id: "32g", name: "32GB DDR5-6000 CL30", gb: 32, speed_factor: 1.00, price_nzd: 219 },
    Ram { id: "64g", name: "64GB DDR5-6400 CL32", gb: 64, speed_factor: 1.02, price_nzd: 429 },
    Ram { id: "96g", name: "96GB DDR5-6000 CL30", gb: 96, speed_factor: 1.01, price_nzd: 649 },
];

const SSDS: &[Ssd] = &[
    Ssd { id: "1t-gen4", name: "1TB PCIe 4.0 NVMe (~5,000 MB/s)",  read_mbs: 5000,  price_nzd: 229 },
    Ssd { id: "2t-gen4", name: "2TB PCIe 4.0 NVMe (~6,000+ MB/s)", read_mbs: 6500,  price_nzd: 528 },
    Ssd { id: "2t-gen5", name: "2TB PCIe 5.0 NVMe (~14,700 MB/s)", read_mbs: 14700, price_nzd: 976 },
];

const PSUS: &[PsuCooler] = &[
    PsuCooler { id: "air-650",     name: "Air Tower + 650W 80+ Gold",       watts: 650,  cooling_delta: 8,  price_nzd: 249 },
    PsuCooler { id: "aio240-850",  name: "240mm AIO + 850W 80+ Gold",       watts: 850,  cooling_delta: 0,  price_nzd: 419 },
    PsuCooler { id: "aio360-1000", name: "360mm AIO + 1000W 80+ Platinum",  watts: 1000, cooling_delta: -5, price_nzd: 649 },
    PsuCooler { id: "loop-1200",   name: "360mm Pro AIO + 1200W Titanium",  watts: 1200, cooling_delta: -9, price_nzd: 949 },
];

const GAMES: &[GameProfile] = &[
    GameProfile { id: "cp2077", name: "Cyberpunk 2077",        genre: "Open-World RPG",   base_1080: 158.0, base_1440: 120.0, base_4k: 66.0,  cpu_weight: 0.25, rt_penalty: 0.44, vram_need: 10 },
    GameProfile { id: "wukong", name: "Black Myth: Wukong",    genre: "Action RPG",       base_1080: 128.0, base_1440: 96.0,  base_4k: 56.0,  cpu_weight: 0.16, rt_penalty: 0.48, vram_need: 10 },
    GameProfile { id: "bg3",    name: "Baldur's Gate 3",       genre: "CRPG (Act 3)",     base_1080: 175.0, base_1440: 145.0, base_4k: 94.0,  cpu_weight: 0.48, rt_penalty: 0.10, vram_need: 8  },
    GameProfile { id: "fh5",    name: "Forza Horizon 5",       genre: "Racing",           base_1080: 230.0, base_1440: 185.0, base_4k: 126.0, cpu_weight: 0.20, rt_penalty: 0.18, vram_need: 8  },
    GameProfile { id: "rdr2",   name: "Red Dead Redemption 2", genre: "Action Adventure", base_1080: 178.0, base_1440: 142.0, base_4k: 92.0,  cpu_weight: 0.22, rt_penalty: 0.12, vram_need: 8  },
    GameProfile { id: "msfs",   name: "MS Flight Sim 2024",    genre: "Flight Sim",       base_1080: 96.0,  base_1440: 78.0,  base_4k: 49.0,  cpu_weight: 0.55, rt_penalty: 0.15, vram_need: 12 },
    GameProfile { id: "val",    name: "Valorant",              genre: "Tactical Shooter", base_1080: 620.0, base_1440: 540.0, base_4k: 380.0, cpu_weight: 0.78, rt_penalty: 0.05, vram_need: 4  },
    GameProfile { id: "cs2",    name: "Counter-Strike 2",      genre: "Competitive FPS",  base_1080: 440.0, base_1440: 345.0, base_4k: 215.0, cpu_weight: 0.58, rt_penalty: 0.05, vram_need: 6  },
];

fn simulate(cfg: &BuildConfig) -> SimulationResult {
    let cpu = &CPUS[cfg.cpu_idx];
    let gpu = &GPUS[cfg.gpu_idx];
    let ram = &RAMS[cfg.ram_idx];
    let ssd = &SSDS[cfg.ssd_idx];
    let psu = &PSUS[cfg.psu_idx];

    let total_price_nzd = cpu.price_nzd + gpu.price_nzd + ram.price_nzd + ssd.price_nzd + psu.price_nzd + 450;

    let gpu_index = match cfg.res {
        Resolution::Fhd1080p => gpu.s1080,
        Resolution::Qhd1440p => gpu.s1440,
        Resolution::Uhd4k => gpu.s4k,
    };
    let gpu_norm = gpu_index / 100.0;
    let cpu_norm = (cpu.game_score / 100.0) * ram.speed_factor;
    let qual_mult = cfg.qual.multiplier();

    let upscale_mult = match cfg.upscaling {
        Upscaling::Native => 1.0,
        Upscaling::Quality => match cfg.res {
            Resolution::Uhd4k => 1.38,
            Resolution::Qhd1440p => 1.28,
            Resolution::Fhd1080p => 1.18,
        },
        Upscaling::FrameGen => {
            let fg_bonus = if gpu.vendor == Vendor::Nvidia && gpu.gen == 50 { 1.85 } else { 1.62 };
            let base_up = match cfg.res {
                Resolution::Uhd4k => 1.32,
                Resolution::Qhd1440p => 1.24,
                Resolution::Fhd1080p => 1.15,
            };
            base_up * fg_bonus
        }
    };

    let res_cpu_shift = match cfg.res {
        Resolution::Fhd1080p => 1.25,
        Resolution::Qhd1440p => 0.95,
        Resolution::Uhd4k => 0.65,
    };

    let mut games = Vec::with_capacity(GAMES.len());
    let mut fps_sum = 0u32;

    for g in GAMES {
        let base = match cfg.res {
            Resolution::Fhd1080p => g.base_1080,
            Resolution::Qhd1440p => g.base_1440,
            Resolution::Uhd4k => g.base_4k,
        };
        let eff_cpu_w = (g.cpu_weight * res_cpu_shift).min(0.85);
        let combined = gpu_norm * (1.0 - eff_cpu_w) + cpu_norm * eff_cpu_w;
        let cpu_cap = base * (0.45 + 0.65 * cpu_norm) * 1.15;
        let mut fps = (base * combined * qual_mult).min(cpu_cap);

        if cfg.ray_tracing {
            let rt_cost = g.rt_penalty * (1.25 - gpu.rt_factor * 0.55);
            fps *= (1.0 - rt_cost).max(0.35);
        }

        let vram_res_extra = match cfg.res {
            Resolution::Uhd4k => 3,
            Resolution::Qhd1440p => 1,
            Resolution::Fhd1080p => 0,
        };
        let vram_needed = g.vram_need + vram_res_extra + if cfg.ray_tracing { 2 } else { 0 };
        if gpu.vram_gb < vram_needed {
            let deficit = (vram_needed - gpu.vram_gb) as f64;
            fps *= (1.0 - deficit * 0.08).max(0.58);
        }

        if ram.gb < 32 && (g.id == "msfs" || g.id == "cp2077") {
            fps *= 0.90;
        }

        fps *= upscale_mult;

        let avg_fps = fps.round().max(18.0) as u32;
        let one_pct_low = ((avg_fps as f64)
            * (0.68 + 0.08 * cpu_norm)
            * if ram.gb >= 32 { 1.0 } else { 0.92 })
        .round()
        .max(12.0) as u32;

        fps_sum += avg_fps;
        games.push(GameResult {
            name: g.name,
            genre: g.genre,
            avg_fps,
            one_pct_low,
        });
    }

    let overall_avg_fps = (fps_sum as f64 / games.len() as f64).round() as u32;

    let cb_single = (115.0 + (cpu.st_score - 75.0) * 1.35).round() as u32;
    let cb_multi = (920.0 + (cpu.mt_score - 40.0) * 26.5).round() as u32;
    let ssd_bonus = if ssd.read_mbs >= 6500 { 0.08 } else { 0.0 };
    let video_export_sec = (210.0 / (0.45 * (cpu.mt_score / 100.0) + 0.55 * (gpu.ai_score / 100.0) + ssd_bonus))
        .round()
        .max(42.0) as u32;
    let blender_vendor_mult = if gpu.vendor == Vendor::Nvidia { 1.25 } else { 0.85 };
    let blender_sec = (115.0 / (0.20 * (cpu.mt_score / 100.0) + 0.80 * (gpu.s4k / 100.0) * blender_vendor_mult))
        .round()
        .max(14.0) as u32;
    let ram_compile_mult = if ram.gb >= 32 { 1.0 } else { 0.8 };
    let compile_sec = (145.0 / (0.85 * (cpu.mt_score / 100.0) + 0.15 * ram_compile_mult + ssd_bonus))
        .round()
        .max(24.0) as u32;
    let llm_8b_toks = (28.0 + gpu.ai_score * 1.35).round() as u32;
    let llm_70b_status = if gpu.vram_gb >= 32 {
        "Fits Q4 in VRAM (~18 tok/s)"
    } else if gpu.vram_gb >= 24 {
        "Partial Offload (~7 tok/s)"
    } else {
        "CPU Spillover (<3 tok/s)"
    };
    let ram_score = if ram.gb >= 64 { 100.0 } else if ram.gb >= 32 { 82.0 } else { 55.0 };
    let ssd_score = if ssd.read_mbs >= 6500 { 95.0 } else { 75.0 };
    let creator_score = (0.35 * cpu.mt_score + 0.40 * gpu.ai_score + 0.15 * ram_score + 0.10 * ssd_score)
        .round()
        .min(100.0) as u32;

    let idle_w = (45.0 + cpu.tdp as f64 * 0.12 + gpu.tdp as f64 * 0.06).round() as u32;
    let gaming_w = (65.0 + cpu.peak_w as f64 * 0.52 + gpu.tdp as f64 * 0.88).round() as u32;
    let peak_w = 80 + cpu.peak_w + gpu.tdp;

    let cpu_temp_c = ((62.0 + (cpu.peak_w as f64 / 250.0) * 22.0 + psu.cooling_delta as f64).round() as i32)
        .clamp(52, 95);
    let gpu_temp_c = ((60.0 + (gpu.tdp as f64 / 575.0) * 18.0 + psu.cooling_delta as f64 * 0.4).round() as i32)
        .clamp(54, 88);

    let res_factor = match cfg.res {
        Resolution::Fhd1080p => 1.15,
        Resolution::Qhd1440p => 1.00,
        Resolution::Uhd4k => 0.82,
    };
    let balance_diff = (gpu_norm / res_factor) - cpu_norm;
    let bottleneck_pct = ((50.0 + balance_diff * 55.0).round() as i32).clamp(8, 92);
    let value_fps_per_100_nzd = (overall_avg_fps as f64 / total_price_nzd as f64) * 100.0;

    SimulationResult {
        total_price_nzd,
        overall_avg_fps,
        games,
        workloads: WorkloadResults {
            cb_single,
            cb_multi,
            video_export_sec,
            blender_sec,
            compile_sec,
            llm_8b_toks,
            llm_70b_status,
            creator_score,
        },
        idle_w,
        gaming_w,
        peak_w,
        cpu_temp_c,
        gpu_temp_c,
        bottleneck_pct,
        value_fps_per_100_nzd,
    }
}

fn bar(val: u32, max_val: u32, width: usize) -> String {
    let filled = ((val.min(max_val) as f64 / max_val.max(1) as f64) * width as f64).round() as usize;
    let mut s = String::with_capacity(width);
    for i in 0..width {
        s.push(if i < filled { '█' } else { '░' });
    }
    s
}

fn print_report(cfg: &BuildConfig, pinned: Option<&BuildConfig>) {
    let cpu = &CPUS[cfg.cpu_idx];
    let gpu = &GPUS[cfg.gpu_idx];
    let ram = &RAMS[cfg.ram_idx];
    let ssd = &SSDS[cfg.ssd_idx];
    let psu = &PSUS[cfg.psu_idx];
    let res = simulate(cfg);

    println!("\n======================================================================");
    println!("  PC SPECS & PERFORMANCE SIMULATOR (RUST / NZD EST. INCL. GST)");
    println!("======================================================================");
    println!("  CPU:     {} ({}, {}, ~${} NZD)", cpu.name, cpu.cores, cpu.boost, cpu.price_nzd);
    println!("  GPU:     {} ({}GB {}, {}W, ~${} NZD)", gpu.name, gpu.vram_gb, gpu.mem_type, gpu.tdp, gpu.price_nzd);
    println!("  RAM:     {} (~${} NZD)", ram.name, ram.price_nzd);
    println!("  SSD:     {} (~${} NZD)", ssd.name, ssd.price_nzd);
    println!("  Cooling: {} (~${} NZD)", psu.name, psu.price_nzd);
    println!("  Target:  {} {} | RT: {} | {}",
        cfg.res.label(),
        cfg.qual.label(),
        if cfg.ray_tracing { "On" } else { "Off" },
        cfg.upscaling.label()
    );
    println!("----------------------------------------------------------------------");
    println!(
        "  Est. Total: ~${} NZD  |  Avg FPS: {}  |  Creator/AI: {}/100  |  Value: {:.1} FPS/$100 NZD",
        res.total_price_nzd, res.overall_avg_fps, res.workloads.creator_score, res.value_fps_per_100_nzd
    );

    if psu.watts < gpu.rec_psu {
        println!(
            "  [WARN] PSU ({}W) is below {}'s {}W recommended capacity!",
            psu.watts, gpu.name, gpu.rec_psu
        );
    }
    if ram.gb < 32 && (gpu.s1440 >= 65.0 || cpu.mt_score >= 80.0) {
        println!("  [INFO] 16GB RAM may bottleneck heavy 2026 titles & creator tasks.");
    }

    println!("\n  GAMING BENCHMARKS (Avg FPS / 1% Low):");
    let max_fps = res.games.iter().map(|g| g.avg_fps).max().unwrap_or(100).max(120);
    for g in &res.games {
        println!(
            "    {:<22} {:>4} FPS (1% Low {:>3})  {}",
            g.name,
            g.avg_fps,
            g.one_pct_low,
            bar(g.avg_fps, max_fps, 22)
        );
    }

    println!("\n  CREATOR, AI & PRODUCTIVITY WORKLOADS:");
    println!("    4K Video Export (10m H.265): {:>4}s", res.workloads.video_export_sec);
    println!("    Blender 3D (Classroom):      {:>4}s", res.workloads.blender_sec);
    println!("    Large C++/Rust Build:        {:>4}s", res.workloads.compile_sec);
    println!("    Local LLM (Llama 3 8B Q4):   {:>4} tok/s  |  70B: {}", res.workloads.llm_8b_toks, res.workloads.llm_70b_status);
    println!("    Cinebench R24 (Est.):        {:>4} Multi / {} Single", res.workloads.cb_multi, res.workloads.cb_single);

    let balance_label = if res.bottleneck_pct < 36 {
        "CPU-Bound"
    } else if res.bottleneck_pct > 64 {
        "GPU-Bound"
    } else {
        "Well Balanced"
    };
    println!("\n  POWER, THERMALS & BALANCE:");
    println!(
        "    Power Draw: {}W Idle / {}W Gaming / {}W Peak (PSU: {}W)",
        res.idle_w, res.gaming_w, res.peak_w, psu.watts
    );
    println!(
        "    Est. Load Temps: CPU {}C / GPU {}C  |  Balance: {} ({}%)",
        res.cpu_temp_c, res.gpu_temp_c, balance_label, res.bottleneck_pct
    );

    if let Some(pin) = pinned {
        let base = simulate(pin);
        let fps_diff = res.overall_avg_fps as i32 - base.overall_avg_fps as i32;
        let price_diff = res.total_price_nzd as i32 - base.total_price_nzd as i32;
        let creator_diff = res.workloads.creator_score as i32 - base.workloads.creator_score as i32;
        println!("\n  A/B COMPARISON VS PINNED RIG A:");
        println!(
            "    Rig A: {} + {}",
            CPUS[pin.cpu_idx].name, GPUS[pin.gpu_idx].name
        );
        println!(
            "    Deltas: {:+} FPS  |  {:+} Creator/AI pts  |  {:+} NZD",
            fps_diff, creator_diff, price_diff
        );
    }
    println!("======================================================================");
}

fn prompt_choice(label: &str) -> String {
    print!("{}", label);
    let _ = io::stdout().flush();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
    input.trim().to_string()
}

fn pick_index<T>(title: &str, items: &[T], fmt: impl Fn(usize, &T) -> String, current: usize) -> usize {
    println!("\n  --- {} ---", title);
    for (i, item) in items.iter().enumerate() {
        let mark = if i == current { "*" } else { " " };
        println!("  {} [{}] {}", mark, i + 1, fmt(i, item));
    }
    let raw = prompt_choice("  Select number (Enter to keep current): ");
    if let Ok(n) = raw.parse::<usize>() {
        if n >= 1 && n <= items.len() {
            return n - 1;
        }
    }
    current
}

fn main() {
    let mut cfg = BuildConfig {
        cpu_idx: 2,
        gpu_idx: 3,
        ram_idx: 1,
        ssd_idx: 1,
        psu_idx: 1,
        res: Resolution::Qhd1440p,
        qual: Quality::Ultra,
        ray_tracing: false,
        upscaling: Upscaling::Native,
    };
    let mut pinned: Option<BuildConfig> = None;

    loop {
        print_report(&cfg, pinned.as_ref());
        println!("\n  MENU:");
        println!("   [1] Change CPU      [2] Change GPU      [3] Change RAM");
        println!("   [4] Change SSD      [5] Change PSU      [6] Toggle Resolution (1080p/1440p/4K)");
        println!("   [7] Toggle Quality  [8] Toggle RayTrace [9] Cycle Upscaling");
        println!("   [P] Load Preset     [C] Pin Rig A       [Q] Quit");

        let choice = prompt_choice("\n  Command: ").to_ascii_lowercase();
        match choice.as_str() {
            "1" => cfg.cpu_idx = pick_index("CPUs (Est. NZD)", CPUS, |_, c| format!("{} ({}, ~${} NZD)", c.name, c.cores, c.price_nzd), cfg.cpu_idx),
            "2" => cfg.gpu_idx = pick_index("GPUs (Est. NZD)", GPUS, |_, g| format!("{} ({}GB, ~${} NZD)", g.name, g.vram_gb, g.price_nzd), cfg.gpu_idx),
            "3" => cfg.ram_idx = pick_index("RAM (Est. NZD)", RAMS, |_, r| format!("{} (~${} NZD)", r.name, r.price_nzd), cfg.ram_idx),
            "4" => cfg.ssd_idx = pick_index("NVMe SSD (Est. NZD)", SSDS, |_, s| format!("{} (~${} NZD)", s.name, s.price_nzd), cfg.ssd_idx),
            "5" => cfg.psu_idx = pick_index("Cooling & PSU (Est. NZD)", PSUS, |_, p| format!("{} (~${} NZD)", p.name, p.price_nzd), cfg.psu_idx),
            "6" => {
                cfg.res = match cfg.res {
                    Resolution::Fhd1080p => Resolution::Qhd1440p,
                    Resolution::Qhd1440p => Resolution::Uhd4k,
                    Resolution::Uhd4k => Resolution::Fhd1080p,
                };
            }
            "7" => {
                cfg.qual = match cfg.qual {
                    Quality::Medium => Quality::High,
                    Quality::High => Quality::Ultra,
                    Quality::Ultra => Quality::Medium,
                };
            }
            "8" => cfg.ray_tracing = !cfg.ray_tracing,
            "9" => {
                cfg.upscaling = match cfg.upscaling {
                    Upscaling::Native => Upscaling::Quality,
                    Upscaling::Quality => Upscaling::FrameGen,
                    Upscaling::FrameGen => Upscaling::Native,
                };
            }
            "p" => {
                println!("\n  Presets: [1] 1080p Budget (9600XT + RTX 5060)  [2] 1440p Sweet Spot (9800X3D + RX 9070 XT)  [3] 4K Flagship (9850X3D + RTX 5090)  [4] Creator & AI (9950X3D + RTX 4090)");
                match prompt_choice("  Select preset: ").as_str() {
                    "1" => cfg = BuildConfig { cpu_idx: 0, gpu_idx: 0, ram_idx: 0, ssd_idx: 0, psu_idx: 0, res: Resolution::Fhd1080p, qual: Quality::High, ray_tracing: false, upscaling: Upscaling::Quality },
                    "2" => cfg = BuildConfig { cpu_idx: 2, gpu_idx: 3, ram_idx: 1, ssd_idx: 1, psu_idx: 1, res: Resolution::Qhd1440p, qual: Quality::Ultra, ray_tracing: false, upscaling: Upscaling::Native },
                    "3" => cfg = BuildConfig { cpu_idx: 3, gpu_idx: 8, ram_idx: 2, ssd_idx: 2, psu_idx: 2, res: Resolution::Uhd4k, qual: Quality::Ultra, ray_tracing: true, upscaling: Upscaling::FrameGen },
                    "4" => cfg = BuildConfig { cpu_idx: 5, gpu_idx: 7, ram_idx: 3, ssd_idx: 2, psu_idx: 2, res: Resolution::Qhd1440p, qual: Quality::Ultra, ray_tracing: true, upscaling: Upscaling::Quality },
                    _ => println!("  Invalid preset."),
                }
            }
            "c" => {
                pinned = Some(cfg);
                println!("  Pinned current rig as Rig A for comparison.");
            }
            "q" => break,
            _ => println!("  Unknown command."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flagship_outperforms_budget() {
        let budget = BuildConfig {
            cpu_idx: 0, gpu_idx: 0, ram_idx: 0, ssd_idx: 0, psu_idx: 0,
            res: Resolution::Qhd1440p, qual: Quality::Ultra, ray_tracing: false, upscaling: Upscaling::Native,
        };
        let flagship = BuildConfig {
            cpu_idx: 3, gpu_idx: 8, ram_idx: 2, ssd_idx: 2, psu_idx: 2,
            res: Resolution::Qhd1440p, qual: Quality::Ultra, ray_tracing: false, upscaling: Upscaling::Native,
        };
        let b_res = simulate(&budget);
        let f_res = simulate(&flagship);
        assert!(f_res.overall_avg_fps > b_res.overall_avg_fps * 2);
        assert!(f_res.workloads.creator_score > b_res.workloads.creator_score);
        assert!(f_res.total_price_nzd > b_res.total_price_nzd);
    }

    #[test]
    fn ray_tracing_reduces_fps() {
        let base = BuildConfig {
            cpu_idx: 2, gpu_idx: 4, ram_idx: 1, ssd_idx: 1, psu_idx: 1,
            res: Resolution::Qhd1440p, qual: Quality::Ultra, ray_tracing: false, upscaling: Upscaling::Native,
        };
        let mut rt = base;
        rt.ray_tracing = true;
        assert!(simulate(&rt).overall_avg_fps < simulate(&base).overall_avg_fps);
    }
}
