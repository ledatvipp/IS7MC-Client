import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import App from "../App";
import type { AiTuneRecommendation, CatalogEntry, LauncherSnapshot, NewsFeed } from "../types";

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    close: vi.fn(),
  }),
}));

const { mockSnapshot, mockVersions, mockAiRec, mockNews } = vi.hoisted(() => {
  const snap: LauncherSnapshot = {
    schema: 1,
    generation: 1,
    launcher_version: "0.7.0",
    data_root_drive: "D:\\",
    platform: { os: "windows", arch: "x86_64", driver_class: "unverified" },
    settings: {
      schema: 1,
      language: "vi",
      minimize_on_launch: true,
      telemetry_consent: false,
      active_profile_id: "p1",
      active_account_id: null,
      update_channel: "internal",
    },
    profiles: [
      {
        schema: 1,
        profile_id: "p1",
        engine: "classic",
        target_version: "1.21.11",
        flavor: "vanilla",
        account_id: null,
        graphics_preset: "high",
        max_fps: 120,
        render_distance: 12,
        ram_mib: null,
        game_dir_id: "p1",
        jvm_preset: "balanced",
        gpu_backend: "auto",
      },
    ],
    accounts: [],
    server_status: {
      endpoint_id: "is7mc-main",
      host: "is7mc.net",
      port: 25565,
      state: "unknown",
      checked_at: "2026-12-20T00:00:00Z",
      stale: true,
    },
    capabilities: [],
    detected_runtimes: [
      { id: "java-21", major_version: 21, vendor: "Oracle HotSpot", managed: false },
    ],
    manifest_sequence: 1,
    manifest_channel: "internal",
  };
  const vers: CatalogEntry[] = [
    {
      version: "26.4.1",
      engine: "classic",
      platform: { os: "windows", arch: "x86_64", driver_class: "unverified" },
      release_order: 0,
      java_major: 25,
      target_protocol: 779,
      status: "pending-test",
      scopes: ["local", "online-is7mc"],
      artifact_ids: [],
      reason_code: "UNTESTED",
    },
    {
      version: "1.21.11",
      engine: "classic",
      platform: { os: "windows", arch: "x86_64", driver_class: "unverified" },
      release_order: 7,
      java_major: 21,
      target_protocol: 774,
      status: "pending-test",
      scopes: ["local", "online-is7mc"],
      artifact_ids: [],
      reason_code: "UNTESTED",
    },
    {
      version: "1.21.4",
      engine: "classic",
      platform: { os: "windows", arch: "x86_64", driver_class: "unverified" },
      release_order: 14,
      java_major: 21,
      target_protocol: 769,
      status: "blocked",
      scopes: ["local"],
      artifact_ids: [],
      reason_code: "SECURITY_BLOCKED",
    },
    {
      version: "26.4.1",
      engine: "native",
      platform: { os: "windows", arch: "x86_64", driver_class: "unverified" },
      release_order: 0,
      engine_build: "horizon-c2fa48c5",
      resource_build: "26.4.1",
      target_protocol: 779,
      status: "pending-test",
      scopes: ["local", "online-is7mc"],
      artifact_ids: [],
      reason_code: "UNTESTED",
    },
    {
      version: "1.21.11",
      engine: "native",
      platform: { os: "windows", arch: "x86_64", driver_class: "unverified" },
      release_order: 7,
      engine_build: "horizon-c2fa48c5",
      resource_build: "26.4.1",
      target_protocol: 774,
      status: "pending-test",
      scopes: ["local", "online-is7mc"],
      artifact_ids: [],
      reason_code: "UNTESTED",
    },
    {
      version: "26w14a",
      engine: "classic",
      platform: { os: "windows", arch: "x86_64", driver_class: "unverified" },
      release_order: 0,
      java_major: 25,
      status: "experimental",
      scopes: ["local"],
      artifact_ids: [],
      reason_code: "MOJANG_SNAPSHOT",
      is_snapshot: true,
    },
  ];
  const aiRec: AiTuneRecommendation = {
    hardware: {
      cpu_name: "13th Gen Intel Core i7-1355U",
      cpu_cores: 10,
      cpu_logical: 12,
      total_ram_mib: 16027,
      available_ram_mib: 8192,
      cpu_max_mhz: 2600,
      gpu_name: "Intel(R) Iris(R) Xe Graphics",
      gpu_vram_mib: 2048,
      display_refresh_hz: 60,
      gpu_tier: "integrated-modern",
    },
    recommended: {
      graphics_preset: "high",
      render_distance: 14,
      max_fps: 120,
      ram_mib: 4096,
      gpu_backend: "auto",
      jvm_preset: "balanced",
    },
    tier_label_vi: "Cân bằng rộng (iGPU thế hệ mới)",
    tier_label_en: "Generous Balanced (Modern iGPU)",
    rationale_vi: [
      "Phát hiện CPU 13th Gen Intel Core i7-1355U (10 nhân / 12 luồng) và 16 GiB RAM.",
    ],
    rationale_en: [
      "Detected 13th Gen Intel Core i7-1355U (10C / 12T) with 16 GiB RAM.",
    ],
    cpu_score: 71,
    gpu_score: 60,
    ram_score: 76,
    bottleneck_vi: "Điểm giới hạn chính: GPU (Intel(R) Iris(R) Xe Graphics).",
    bottleneck_en: "Primary limiter: GPU (Intel(R) Iris(R) Xe Graphics).",
    presets: [
      {
        id: "balanced-generous",
        label_vi: "Đẹp & Mượt (Khuyên dùng)",
        label_en: "Balanced & Rich",
        desc_vi: "Cân bằng rộng rãi.",
        desc_en: "Generous headroom.",
        patch: {
          graphics_preset: "high",
          render_distance: 14,
          max_fps: 120,
          ram_mib: 4096,
          gpu_backend: "auto",
          jvm_preset: "balanced",
        },
      },
      {
        id: "max-quality",
        label_vi: "Tối đa Chất lượng",
        label_en: "Max Visuals",
        desc_vi: "Tầm nhìn xa.",
        desc_en: "Long view distance.",
        patch: {
          graphics_preset: "high",
          render_distance: 18,
          max_fps: 120,
          ram_mib: 4096,
          gpu_backend: "auto",
          jvm_preset: "balanced",
        },
      },
      {
        id: "pvp-fps",
        label_vi: "Ưu tiên FPS (PvP / Boss)",
        label_en: "High FPS",
        desc_vi: "Tăng trần FPS.",
        desc_en: "Higher FPS cap.",
        patch: {
          graphics_preset: "balanced",
          render_distance: 12,
          max_fps: 144,
          ram_mib: 4096,
          gpu_backend: "auto",
          jvm_preset: "high-throughput",
        },
      },
    ],
  };
  const news: NewsFeed = {
    live_synced: false,
    items: [
      {
        id: "changelog-0.3.1",
        category: "Cập Nhật",
        title: "[v0.3.1] Trang Tin Tức & Changelog",
        author_name: "IS7MC Client",
        date_label: "22:00 20/12/2026",
        short_date: "20/12/2026",
        body_lines: ["Nhấn v0.1.0 để mở trang tin tức giống hệt Website-IS7MC."],
        code_chips: ["is7mc.net"],
        tags: ["@Launcher"],
        url: "https://is7mc.net/news",
        source: "launcher-changelog",
      },
      {
        id: "changelog-0.1.0",
        category: "Thông Báo",
        title: "[v0.1.0] Khởi tạo IS7MC Client Core",
        author_name: "IS7MC Network",
        date_label: "18:00 20/12/2026",
        short_date: "20/12/2026",
        body_lines: ["Tách biệt Microsoft và Offline."],
        code_chips: [],
        tags: ["@Core"],
        url: null,
        source: "launcher-changelog",
      },
    ],
  };
  return { mockSnapshot: snap, mockVersions: vers, mockAiRec: aiRec, mockNews: news };
});

vi.mock("../api", () => ({
  launcherApi: {
    getSnapshot: vi.fn().mockResolvedValue(mockSnapshot),
    listVersions: vi.fn().mockResolvedValue(mockVersions),
    saveProfile: vi.fn().mockImplementation(async (_id, patch, gen) => ({
      profile: { ...mockSnapshot.profiles[0], ...patch },
      generation: gen + 1,
    })),
    setLanguage: vi.fn(),
    createOfflineProfile: vi.fn(),
    selectAccount: vi.fn(),
    removeAccount: vi.fn(),
    beginMicrosoftBrowserLogin: vi.fn(),
    beginMicrosoftLogin: vi.fn(),
    setMsClientId: vi.fn(),
    pollMicrosoftLogin: vi.fn(),
    cancelMicrosoftLogin: vi.fn(),
    stopGame: vi.fn(),
    openExternalUrl: vi.fn(),
    openInstanceFolder: vi.fn().mockResolvedValue("D:\\LD Client\\.build-cache\\app-data\\instances\\p1"),
    beginPlay: vi.fn(),
    cancelOperation: vi.fn(),
    repairInstance: vi.fn(),
    cachePreview: vi.fn(),
    cacheCleanup: vi.fn(),
    exportDiagnostics: vi.fn(),
    checkUpdate: vi.fn().mockResolvedValue({
      offer_id: "c1",
      channel: "stable",
      available: false,
      current_version: "0.7.0",
      can_rollback: false,
    }),
    applyLauncherUpdate: vi.fn(),
    getServerStatus: vi.fn().mockResolvedValue(mockSnapshot.server_status),
    recommendAiSettings: vi.fn().mockResolvedValue(mockAiRec),
    getNewsFeed: vi.fn().mockResolvedValue(mockNews),
    onEvent: vi.fn().mockResolvedValue(() => {}),
  },
}));

describe("IS7MC Desktop UI", () => {
  it("renders updated eyebrow, 2-column bottom bar without status cell, no micro-meta line, and icon-only Settings", async () => {
    render(<App />);
    await waitFor(() => expect(screen.getByText("CHƠI NGAY")).toBeInTheDocument());
    expect(screen.getByRole("heading", { name: "IS7MC LAUNCHER" })).toBeInTheDocument();
    expect(screen.getByText("IS7MC NETWORK // LAUNCHER")).toBeInTheDocument();
    expect(screen.queryByText(/03 \/\/ TRẠNG THÁI/)).not.toBeInTheDocument();
    expect(screen.queryByText(/8 chunks · 60 FPS/)).not.toBeInTheDocument();

    // Window controls: Minimize & Close present, Maximize removed
    expect(screen.getByRole("button", { name: "Minimize" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Close" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Maximize" })).not.toBeInTheDocument();

    // Settings & Folder buttons sit in the bottom-right footer dock
    const footer = document.querySelector("footer");
    expect(footer).not.toBeNull();
    const settingsBtn = screen.getByRole("button", { name: "Cài đặt" });
    expect(settingsBtn.textContent?.trim()).toBe("");
    expect(footer?.contains(settingsBtn)).toBe(true);
    const folderBtn = screen.getByRole("button", { name: "Mở thư mục game" });
    expect(folderBtn.textContent?.trim()).toBe("");
    expect(footer?.contains(folderBtn)).toBe(true);

    fireEvent.click(folderBtn);
    const { launcherApi } = await import("../api");
    expect(launcherApi.openInstanceFolder).toHaveBeenCalledWith("p1");

    // Website button opens https://www.is7mc.net/
    fireEvent.click(screen.getByRole("button", { name: "Trang chủ" }));
    expect(launcherApi.openExternalUrl).toHaveBeenCalledWith("https://www.is7mc.net/");

    expect(screen.getAllByText("is7mc.net").length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText(/IS7MC/i, { selector: ".promo-title" })).toBeVisible();

    // Clicking any of the 3 window dots collapses the promo banner
    const dots = screen.getAllByRole("button", { name: /Thu nhỏ bảng quảng cáo/i });
    expect(dots.length).toBeGreaterThanOrEqual(3);
    fireEvent.click(dots[0]);
    expect(dots[0]).toHaveAttribute("aria-expanded", "false");
  });

  it("shakes Play button and centered Dynamic Island when pressing Play without an account", async () => {
    const { launcherApi } = await import("../api");
    render(<App />);
    await waitFor(() => expect(screen.getByText("CHƠI NGAY")).toBeInTheDocument());

    const playBtn = screen.getByRole("button", { name: /CHƠI NGAY/ });
    const islandBtn = screen.getByRole("button", { name: /Chưa chọn tài khoản/ });
    expect(playBtn).not.toHaveClass("shake-alert");
    expect(islandBtn).not.toHaveClass("shake-alert");

    fireEvent.click(playBtn);
    await waitFor(() =>
      expect(screen.getByRole("button", { name: /CHƠI NGAY/ })).toHaveClass("shake-alert"),
    );
    expect(screen.getByRole("button", { name: /Chưa chọn tài khoản/ })).toHaveClass("shake-alert");
    expect(launcherApi.beginPlay).not.toHaveBeenCalled();
  });

  it("opens News & Changelog overlay matching Website-IS7MC when clicking version pill", async () => {
    render(<App />);
    await waitFor(() => expect(screen.getByText("v0.7.0")).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: /v0\.7\.0/ }));

    await waitFor(() => expect(screen.getByText("DANH SÁCH BẢN TIN")).toBeInTheDocument());
    expect(screen.getAllByText("TIN TỨC").length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText("MỚI NHẤT.")).toBeInTheDocument();
    expect(screen.getAllByText(/\[v0\.3\.1\]/).length).toBeGreaterThanOrEqual(1);

    fireEvent.click(screen.getByRole("button", { name: /\[v0\.1\.0\]/ }));
    expect(screen.getByText("Tách biệt Microsoft và Offline.")).toBeInTheDocument();

    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  });

  it("hides Offline name field on Microsoft tab and shows it only on Offline tab", async () => {
    render(<App />);
    await waitFor(() => expect(screen.getByText("Chưa chọn tài khoản")).toBeInTheDocument());
    fireEvent.click(screen.getByText("Chưa chọn tài khoản"));

    expect(screen.getByRole("tab", { name: "Microsoft" })).toHaveAttribute("aria-selected", "true");
    expect(screen.queryByPlaceholderText(/Tên người chơi/)).not.toBeInTheDocument();

    const closeBtns = screen.getAllByRole("button", { name: "Đóng" });
    expect(closeBtns).toHaveLength(1);
    expect(closeBtns[0].textContent?.trim()).toBe("");

    fireEvent.click(screen.getByRole("tab", { name: "Offline" }));
    expect(screen.getByPlaceholderText(/Tên người chơi/)).toBeInTheDocument();
    expect(
      screen.queryByText(/Không giả danh tài khoản Microsoft/i),
    ).not.toBeInTheDocument();

    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  });

  it("uses updated VersionModal with IS7 Horizon, Loader above Version, defaults to latest, no Recommended/Back", async () => {
    const { launcherApi } = await import("../api");
    render(<App />);
    await waitFor(() => expect(screen.getByRole("button", { name: "Phiên bản" })).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Phiên bản" }));

    // Defaults to latest version (26.4.1), shown in the list and on the apply button
    expect(screen.getByRole("option", { name: /26\.4\.1/ })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByRole("button", { name: "Áp dụng · 26.4.1" })).toBeInTheDocument();
    expect(screen.queryByText(/Khuyên dùng/i)).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Quay lại/i })).not.toBeInTheDocument();

    // Loader appears BEFORE Game Version in DOM order
    const loader = screen.getByRole("tablist", { name: "Loader" });
    const versionList = screen.getByRole("listbox", { name: "Phiên bản" });
    expect(
      Boolean(loader.compareDocumentPosition(versionList) & Node.DOCUMENT_POSITION_FOLLOWING),
    ).toBe(true);

    // Toggle snapshot checkbox -> calls live listVersions with includeSnapshots = true
    const snapCheckbox = screen.getByRole("checkbox", { name: /Snapshot/i });
    fireEvent.click(snapCheckbox);
    await waitFor(() =>
      expect(launcherApi.listVersions).toHaveBeenCalledWith(undefined, true, false),
    );

    // Pick 1.21.4 -> shows security warning
    expect(screen.getByRole("option", { name: /26w14a/ })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("option", { name: /1\.21\.4/ }));
    expect(screen.getByText(/tạm khóa chế độ Online IS7MC/i)).toBeInTheDocument();

    // Pick Fabric tối ưu -> reveals Fabric version channel (Ổn định / Mới nhất)
    fireEvent.click(screen.getByRole("tab", { name: "Fabric tối ưu" }));
    expect(screen.getByRole("tab", { name: "Ổn định" })).toHaveAttribute("aria-selected", "true");
    fireEvent.click(screen.getByRole("tab", { name: "Mới nhất" }));
    expect(screen.getByRole("tab", { name: "Mới nhất" })).toHaveAttribute("aria-selected", "true");

    // Switch to IS7 Horizon -> hides Loader & Fabric channel and resets to latest (26.4.1)
    fireEvent.click(screen.getByRole("tab", { name: /IS7 Horizon/ }));
    expect(screen.queryByRole("tab", { name: "Fabric tối ưu" })).not.toBeInTheDocument();
    expect(screen.getByRole("option", { name: /26\.4\.1/ })).toHaveAttribute("aria-selected", "true");
  });

  it("runs AI Điều chỉnh v2 with 3 presets, diff preview, and apply-save", async () => {
    const { launcherApi } = await import("../api");
    render(<App />);
    await waitFor(() => expect(screen.getByRole("button", { name: "Cài đặt" })).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Cài đặt" }));

    fireEvent.click(screen.getByRole("button", { name: "AI Điều chỉnh" }));
    await waitFor(() =>
      expect(screen.getAllByText(/i7-1355U/).length).toBeGreaterThanOrEqual(1),
    );
    expect(launcherApi.recommendAiSettings).toHaveBeenCalledWith("p1");
    expect(screen.getByRole("button", { name: /Quét lại/ })).toBeInTheDocument();
    expect(screen.getByText("Cân bằng rộng (iGPU thế hệ mới)")).toBeInTheDocument();
    expect(screen.getByText(/18c · 120 FPS · 4 GB/)).toBeInTheDocument();
    expect(screen.getByText("Giới hạn")).toBeInTheDocument();

    // Switch to Max Visuals preset and apply & save
    fireEvent.click(screen.getByRole("tab", { name: /Tối đa Chất lượng/ }));
    fireEvent.click(screen.getByRole("button", { name: "Áp dụng & Lưu ngay" }));

    await waitFor(() =>
      expect(screen.getByText("18 chunks")).toBeInTheDocument(),
    );
    expect(launcherApi.saveProfile).toHaveBeenCalled();

    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  });

  it("supports selecting PvP & Boost FPS presets in VersionModal and toggling modules in SettingsModal", async () => {
    const { launcherApi } = await import("../api");
    render(<App />);
    await waitFor(() => expect(screen.getByRole("button", { name: "Phiên bản" })).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Phiên bản" }));

    // Selecting Fabric tối ưu shows the 4-preset PvP & Boost FPS selector
    fireEvent.click(screen.getByRole("tab", { name: "Fabric tối ưu" }));
    expect(screen.getByRole("tab", { name: /PvP \+ FPS/ })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("tab", { name: /PvP Pro/ }));
    expect(screen.getByRole("tab", { name: /PvP Pro/ })).toHaveAttribute("aria-selected", "true");

    // Switching to IS7 Horizon keeps the 1:1 Rust PvP pack selector visible
    fireEvent.click(screen.getByRole("tab", { name: /IS7 Horizon/ }));
    expect(screen.getByRole("tab", { name: /PvP \+ FPS/ })).toBeInTheDocument();
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());

    // Open Settings -> PvP & Mods tab -> pick PvP Pro -> toggle Fullbright off -> Save
    fireEvent.click(screen.getByRole("button", { name: "Cài đặt" }));
    fireEvent.click(screen.getByRole("tab", { name: "PvP & Mods" }));
    expect(screen.getByText(/GrimAC Safe/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("tab", { name: /PvP Pro/ }));
    const fullbrightSwitch = screen.getByRole("switch", { name: /Fullbright/i });
    expect(fullbrightSwitch).toHaveAttribute("aria-checked", "true");
    fireEvent.click(fullbrightSwitch);
    expect(fullbrightSwitch).toHaveAttribute("aria-checked", "false");

    fireEvent.click(screen.getByRole("button", { name: "Lưu" }));
    await waitFor(() =>
      expect(launcherApi.saveProfile).toHaveBeenCalledWith(
        "p1",
        expect.objectContaining({
          pvp_preset: "pvp-pro",
          pvp_modules: expect.not.arrayContaining(["fullbright"]),
        }),
        expect.any(Number),
      ),
    );
  });

  it("patches non-terminal progress events in-place without refetching snapshot and pauses when hidden", async () => {
    const { launcherApi } = await import("../api");
    let emitEvent: ((ev: any) => void) | undefined;
    vi.mocked(launcherApi.onEvent).mockImplementation(async (cb) => {
      emitEvent = cb;
      return () => {};
    });

    render(<App />);
    await waitFor(() => expect(screen.getByText("CHƠI NGAY")).toBeInTheDocument());
    const callsAfterBoot = vi.mocked(launcherApi.getSnapshot).mock.calls.length;

    // Non-terminal download progress updates progress UI without calling getSnapshot().
    emitEvent?.({
      schema: 1,
      operation_id: "op-1",
      generation: 1,
      sequence: 2,
      kind: "progress",
      state: "downloading",
      phase: "downloading_mods",
      bytes_received: 5,
      bytes_verified: 5,
      bytes_total: 10,
      message_key: "phase.downloading_mods",
      terminal: false,
    });
    await waitFor(() => expect(screen.getByText(/50%/)).toBeInTheDocument());
    expect(vi.mocked(launcherApi.getSnapshot).mock.calls.length).toBe(callsAfterBoot);

    // Terminal event triggers a fresh snapshot fetch.
    emitEvent?.({
      schema: 1,
      operation_id: "op-1",
      generation: 1,
      sequence: 100,
      kind: "terminal",
      state: "completed",
      phase: "exited",
      bytes_received: 10,
      bytes_verified: 10,
      bytes_total: 10,
      message_key: "state.completed",
      terminal: true,
    });
    await waitFor(() =>
      expect(vi.mocked(launcherApi.getSnapshot).mock.calls.length).toBe(callsAfterBoot + 1),
    );

    // Hiding the document pauses all launcher animations/timers via .app-paused.
    const originalVis = Object.getOwnPropertyDescriptor(document, "visibilityState");
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      get: () => "hidden",
    });
    fireEvent(document, new Event("visibilitychange"));
    await waitFor(() =>
      expect(document.querySelector(".app-shell")).toHaveClass("app-paused"),
    );
    if (originalVis) {
      Object.defineProperty(document, "visibilityState", originalVis);
    } else {
      Object.defineProperty(document, "visibilityState", {
        configurable: true,
        get: () => "visible",
      });
    }
    fireEvent(document, new Event("visibilitychange"));
  });

  it("renders signature update pill delta and hydrated UpdateActionButton inside NewsOverlay", async () => {
    const { launcherApi } = await import("../api");
    const mockOffer = {
      offer_id: "offer-095",
      available: true,
      channel: "stable",
      current_version: "0.7.0",
      target_version: "0.9.5",
      download_url: "https://github.com/ledatvipp/IS7MC-Client/releases/download/v0.9.5/ld-client-desktop.exe",
      sha256: "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789",
      release_url: "https://github.com/ledatvipp/IS7MC-Client/releases/tag/v0.9.5",
      manifest_verified: true,
      can_rollback: true,
    };
    vi.mocked(launcherApi.checkUpdate).mockResolvedValue(mockOffer);
    vi.mocked(launcherApi.applyLauncherUpdate).mockResolvedValue(undefined);

    render(<App />);
    await waitFor(
      () => {
        const pill = document.querySelector(".version-pill-btn");
        expect(pill).toHaveClass("is-update-ready");
        expect(pill).toHaveTextContent("v0.7.0 → v0.9.5");
        expect(pill).toHaveTextContent("CẬP NHẬT");
      },
      { timeout: 3000 },
    );

    fireEvent.click(document.querySelector(".version-pill-btn") as HTMLElement);
    await waitFor(() => expect(screen.getByText("SHA-256")).toBeInTheDocument());
    const updateBtn = screen.getByRole("button", { name: /Tải & Cập nhật v0\.9\.5/i });
    fireEvent.click(updateBtn);
    await waitFor(() =>
      expect(launcherApi.applyLauncherUpdate).toHaveBeenCalledWith(mockOffer),
    );
  });
});
