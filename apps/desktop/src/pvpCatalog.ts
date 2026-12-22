import type { Language, PvpPresetId } from "./types";

export interface PvpPresetMeta {
  id: PvpPresetId;
  labelVi: string;
  labelEn: string;
  tagVi: string;
  tagEn: string;
  descVi: string;
  descEn: string;
  fabricCount: string;
  modules: string[];
}

export interface PvpModuleMeta {
  id: string;
  group: "fps" | "pvp" | "qol";
  nameVi: string;
  nameEn: string;
  /** What the module does on Java Classic, where it installs the mods in `fabricLabel`. */
  descVi: string;
  descEn: string;
  /** What the launcher actually turns on in IS7 Horizon, where that differs. */
  native?: { nameVi?: string; nameEn?: string; descVi: string; descEn: string };
  fabricLabel: string;
  rustLabel: string;
  keybindHint?: string;
}

export const PVP_PRESETS: PvpPresetMeta[] = [
  {
    id: "fps-boost",
    labelVi: "Boost FPS",
    labelEn: "FPS Boost",
    tagVi: "NHẸ NHẤT",
    tagEn: "LIGHT",
    descVi: "Tối ưu FPS, RAM, mạng & tốc độ load thuần túy.",
    descEn: "Pure FPS, RAM, network & fast-load optimizations.",
    fabricCount: "13+ mod",
    modules: ["fps-core", "extra-culling", "network-krypton", "fast-load"],
  },
  {
    id: "pvp-fps",
    labelVi: "PvP + FPS",
    labelEn: "PvP + FPS",
    tagVi: "PHỔ BIẾN",
    tagEn: "POPULAR",
    descVi: "Đầy đủ HUD PvP, Keystrokes, CPS, Low Fire, Zoom, Fullbright.",
    descEn: "Full PvP HUD, Keystrokes, CPS, Low Fire, Zoom & Fullbright.",
    fabricCount: "20+ mod",
    modules: [
      "fps-core",
      "extra-culling",
      "network-krypton",
      "fast-load",
      "hud-suite",
      "custom-crosshair",
      "low-fire",
      "hit-color",
      "toggle-sprint",
      "hurt-cam",
      "fullbright",
      "zoom",
      "chat-qol",
    ],
  },
  {
    id: "pvp-pro",
    labelVi: "PvP Pro",
    labelEn: "PvP Pro",
    tagVi: "ĐẦY ĐỦ",
    tagEn: "FULL",
    descVi: "PvP + FPS kèm đếm totem, đèn động & các tiện ích nâng cao.",
    descEn: "PvP + FPS plus totem counter, dynamic lights & advanced extras.",
    fabricCount: "25+ mod",
    modules: [
      "fps-core",
      "extra-culling",
      "network-krypton",
      "fast-load",
      "hud-suite",
      "custom-crosshair",
      "low-fire",
      "hit-color",
      "toggle-sprint",
      "hurt-cam",
      "fullbright",
      "zoom",
      "chat-qol",
      "totem-kit",
      "dynamic-lights",
      "legacy-18",
    ],
  },
  {
    id: "vanilla-clean",
    labelVi: "Gốc",
    labelEn: "Clean",
    tagVi: "VANILLA",
    tagEn: "VANILLA",
    descVi: "Tắt toàn bộ HUD/tính năng PvP; giữ giao diện Minecraft nguyên bản.",
    descEn: "Disables PvP/HUD tweaks for a clean vanilla look.",
    fabricCount: "Lõi nhẹ",
    modules: ["fps-core"],
  },
];

export const PVP_MODULES: PvpModuleMeta[] = [
  // ── Boost FPS ──
  {
    id: "fps-core",
    group: "fps",
    nameVi: "Lõi Boost FPS",
    nameEn: "FPS Core Stack",
    descVi: "Render nhanh, giảm RAM, ẩn thực thể sau tường.",
    descEn: "Faster rendering, lower RAM & hidden entity culling.",
    fabricLabel: "Sodium · Extra · Lithium · FerriteCore · Dynamic FPS · EntityCulling",
    rustLabel: "Rust Native · EntityCulling & ParticleCulling (async) · GPU Culling · Parallel Tick",
  },
  {
    id: "extra-culling",
    group: "fps",
    nameVi: "Culling Mở Rộng",
    nameEn: "Extra Culling",
    descVi: "Cắt mặt khối thừa & bỏ vòng lặp client không cần thiết.",
    descEn: "Skips hidden block faces & redundant client ticks.",
    fabricLabel: "MoreCulling · BadOptimizations",
    rustLabel: "Rust Native · LeafCulling (hidden) · 7× BlockEntity Cache",
  },
  {
    id: "network-krypton",
    group: "fps",
    nameVi: "Tối Ưu Mạng",
    nameEn: "Network Stack",
    descVi: "Giảm CPU xử lý gói tin & ổn định ping khi PvP.",
    descEn: "Lower packet overhead & steadier multiplayer pacing.",
    native: {
      descVi: "Tự kết nối lại khi rớt mạng & luôn chừa kênh cho âm thanh giao diện.",
      descEn: "Reconnects after a drop & keeps a sound channel free for the interface.",
    },
    fabricLabel: "Krypton",
    rustLabel: "Rust Native · autoReconnect · uiSoundReserve",
  },
  {
    id: "fast-load",
    group: "fps",
    nameVi: "Load & Thoát Nhanh",
    nameEn: "Fast Load & Quit",
    descVi: "Thoát thế giới tức thì & đổi ngôn ngữ không đóng băng.",
    descEn: "Instant world exit & zero-freeze language reload.",
    native: {
      descVi: "Giảm hạt: ẩn hạt vỡ khối. Horizon vốn đã nạp tài nguyên bất đồng bộ.",
      descEn: "Fewer particles: hides block-break particles. Horizon already loads resources asynchronously.",
    },
    fabricLabel: "FastQuit · Language Reload",
    rustLabel: "Rust Native · hideBlockParticles · particles:1",
  },
  // ── PvP HUD & Combat ──
  {
    id: "hud-suite",
    group: "pvp",
    nameVi: "HUD PvP Đầy Đủ",
    nameEn: "Full PvP HUD",
    descVi: "Keystrokes, CPS, FPS, Ping, Combo, Reach, Giáp, Hiệu ứng, Tọa độ.",
    descEn: "Keystrokes, CPS, FPS, Ping, Combo, Reach, Armor, Effects & Coords.",
    fabricLabel: "AxolotlClient HUD",
    rustLabel: "Rust Native · 13 HUD Widgets",
    keybindHint: "R-Shift",
  },
  {
    id: "custom-crosshair",
    group: "pvp",
    nameVi: "Tâm Ngắm & Viền Khối",
    nameEn: "Crosshair & Outline",
    descVi: "Tâm ngắm & viền khối tuỳ chỉnh được trong game qua AxolotlClient.",
    descEn: "Crosshair and block outline, adjustable in-game through AxolotlClient.",
    native: {
      descVi: "Tâm chữ thập trắng có viền & chấm giữa, đỏ khi trỏ địch, viền khối cyan.",
      descEn: "Outlined white crosshair with a dot, red on a target, cyan block outline.",
    },
    fabricLabel: "AxolotlClient Crosshair",
    rustLabel: "Rust Native · crosshair & outline",
  },
  {
    id: "low-fire",
    group: "pvp",
    nameVi: "Low Fire · Khiên/Totem Gọn",
    nameEn: "Low Fire & Compact UI",
    descVi: "Chỉnh lửa & khiên gọn trong game qua AxolotlClient.",
    descEn: "Lower fire & shield, adjustable in-game through AxolotlClient.",
    native: {
      descVi: "Hạ lửa 40%, khiên còn 70%, hiệu ứng totem còn 60%.",
      descEn: "Fire lowered 40%, shield at 70%, totem pop at 60%.",
    },
    fabricLabel: "AxolotlClient Visuals",
    rustLabel: "Rust Native · lowFire:40 · shield:70%",
  },
  {
    id: "hit-color",
    group: "pvp",
    nameVi: "Màu Hit & Số Enchant",
    nameEn: "Hit Tint & Numeric Enchants",
    descVi: "Đổi màu khi đánh trúng qua AxolotlClient.",
    descEn: "Hit tint through AxolotlClient.",
    native: {
      descVi: "Nhấn đỏ 40% khi đánh trúng & hiện Sharpness 5 thay vì V.",
      descEn: "40% red hit flash & numeric enchantment levels.",
    },
    fabricLabel: "AxolotlClient HitColor",
    rustLabel: "Rust Native · hit:40% · numericEnchants",
  },
  {
    id: "toggle-sprint",
    group: "pvp",
    nameVi: "Toggle Sprint & Sneak",
    nameEn: "Toggle Sprint & Sneak",
    descVi: "Nhấn 1 lần giữ chạy nhanh / cúi, không mỏi tay khi combo.",
    descEn: "Vanilla-native toggle sprint and crouch.",
    fabricLabel: "AxolotlClient + options.txt",
    rustLabel: "Rust Native · options.txt",
  },
  {
    id: "hurt-cam",
    group: "pvp",
    nameVi: "Giảm Rung Màn (Hurt Cam)",
    nameEn: "Reduced Hurt Cam",
    descVi: "Giảm rung camera khi nhận sát thương xuống 25%.",
    descEn: "Reduces damage camera shake to 25%.",
    fabricLabel: "BetterHurtCam",
    rustLabel: "Rust Native · damageTiltStrength:0.25",
  },
  {
    id: "legacy-18",
    group: "pvp",
    nameVi: "Cảm Giác Đánh 1.8.9",
    nameEn: "1.8.9 Visual Feel",
    descVi: "Chỉ có trên IS7 Horizon; Java Classic chưa cài mod cho mục này.",
    descEn: "IS7 Horizon only; Java Classic installs no mod for this yet.",
    native: {
      descVi: "Dáng cầm, block-hit & cúi kiểu 1.8 — chỉ thị giác, không đổi gói tin.",
      descEn: "1.8 poses, block-hit & snap sneak — visual only, packets untouched.",
    },
    fabricLabel: "Chỉ Horizon",
    rustLabel: "Rust Native · combatFeel:legacy",
  },
  // ── Utilities & Visuals ──
  {
    id: "fullbright",
    group: "qol",
    nameVi: "Fullbright (Nhìn Đêm)",
    nameEn: "Fullbright",
    descVi: "Sáng rõ hang động/đêm tối (phím G). Trên server multiplayer, Horizon tự tắt để tuân thủ fair-play.",
    descEn: "Bright caves & nights toggled with G (held off on remote multiplayer for fair play on Horizon).",
    fabricLabel: "Gamma Utils",
    rustLabel: "Rust Native · fullbright (G · SP/LAN)",
    keybindHint: "G",
  },
  {
    id: "zoom",
    group: "qol",
    nameVi: "Zoom Mượt (Kiểu OptiFine)",
    nameEn: "Smooth Zoom",
    descVi: "Phóng to 4× mượt mà, tự giảm độ nhạy chuột khi giữ phím C.",
    descEn: "Smooth 4× zoom with auto sensitivity scaling on C.",
    fabricLabel: "AxolotlClient Zoom",
    rustLabel: "Rust Native · Built-in Smooth Zoom (C · 4×)",
    keybindHint: "C",
  },
  {
    id: "chat-qol",
    group: "qol",
    nameVi: "Chat, Kho Đồ & Thức Ăn",
    nameEn: "Chat, Inventory & Food",
    descVi: "Bão hòa thức ăn, kéo chuột trong kho đồ, avatar trong chat.",
    descEn: "Food saturation, mouse tweaks in inventories, chat heads.",
    native: {
      nameVi: "Chat Tiện Ích",
      nameEn: "Chat Tools",
      descVi: "Giờ gửi, gộp tin lặp, chép tin, tìm Ctrl+F & chat trượt mượt.",
      descEn: "Timestamps, compact repeats, copy, Ctrl+F search & smooth chat.",
    },
    fabricLabel: "AppleSkin · Mouse Tweaks · Chat Heads",
    rustLabel: "Rust Native · Timestamp · Compact · Copy · Ctrl+F",
  },
  {
    id: "totem-kit",
    group: "qol",
    nameVi: "Bộ PvP Pro (Totem/Shulker)",
    nameEn: "Pro Kit (Totem/Shulker)",
    descVi: "Đếm totem, xem nhanh shulker box & menu cấu hình mod.",
    descEn: "Totem counter, shulker previews & Mod Menu.",
    native: {
      nameVi: "Bộ Totem",
      nameEn: "Totem Kit",
      descVi: "Đếm totem mang theo (kể cả tay phụ) trên HUD & hiệu ứng totem 60%.",
      descEn: "Carried totems (off hand included) counted on the HUD & 60% totem pop.",
    },
    fabricLabel: "TotemCounter · ShulkerBoxTooltip · Mod Menu",
    rustLabel: "Rust Native · Đếm totem · totemSize:60 · Shulker cache",
  },
  {
    id: "dynamic-lights",
    group: "qol",
    nameVi: "Đèn Động (Dynamic Lights)",
    nameEn: "Dynamic Lights",
    descVi: "Đuốc cầm tay & vật phẩm phát sáng chiếu sáng xung quanh.",
    descEn: "Held torches & glowing items cast light around you.",
    fabricLabel: "LambDynamicLights",
    rustLabel: "Rust Native · dynamicLights",
  },
  {
    id: "shaders-iris",
    group: "qol",
    nameVi: "Hỗ Trợ Shader (Tùy Chọn)",
    nameEn: "Shader Support (Opt-in)",
    descVi: "Cài Iris Shaders trên Fabric (Horizon có sẵn bộ shader riêng).",
    descEn: "Installs Iris Shaders on Fabric (Horizon ships native shaders).",
    fabricLabel: "Iris Shaders",
    rustLabel: "Rust Native · Built-in Shaders · shadowCache",
  },
];

export function defaultModulesForPreset(preset: PvpPresetId): string[] {
  return PVP_PRESETS.find((p) => p.id === preset)?.modules ?? PVP_PRESETS[0].modules;
}

export function pvpPresetLabel(lang: Language, preset?: string | null): string {
  const found = PVP_PRESETS.find((p) => p.id === preset) ?? PVP_PRESETS[0];
  return lang === "vi" ? found.labelVi : found.labelEn;
}
