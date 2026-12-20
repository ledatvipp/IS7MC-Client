import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import App from "../App";
import type { AiTuneRecommendation, CatalogEntry, LauncherSnapshot } from "../types";

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    close: vi.fn(),
  }),
}));

const { mockSnapshot, mockVersions, mockAiRec } = vi.hoisted(() => {
  const snap: LauncherSnapshot = {
    schema: 1,
    generation: 1,
    launcher_version: "0.1.0",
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
      host: "play.is7mc.net",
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
  ];
  const aiRec: AiTuneRecommendation = {
    hardware: {
      cpu_name: "13th Gen Intel Core i7-1355U",
      cpu_cores: 10,
      cpu_logical: 12,
      total_ram_mib: 16027,
      gpu_name: "Intel(R) Iris(R) Xe Graphics",
      gpu_vram_mib: 2048,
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
      "GPU: Intel(R) Iris(R) Xe Graphics — giữ đồ họa đẹp và nới tầm nhìn lên 14 chunks.",
    ],
    rationale_en: [
      "Detected 13th Gen Intel Core i7-1355U (10C / 12T) with 16 GiB RAM.",
    ],
  };
  return { mockSnapshot: snap, mockVersions: vers, mockAiRec: aiRec };
});

vi.mock("../api", () => ({
  launcherApi: {
    getSnapshot: vi.fn().mockResolvedValue(mockSnapshot),
    listVersions: vi.fn().mockResolvedValue(mockVersions),
    saveProfile: vi.fn(),
    setLanguage: vi.fn(),
    createOfflineProfile: vi.fn(),
    selectAccount: vi.fn(),
    removeAccount: vi.fn(),
    beginMicrosoftLogin: vi.fn(),
    beginPlay: vi.fn(),
    cancelOperation: vi.fn(),
    repairInstance: vi.fn(),
    cachePreview: vi.fn(),
    cacheCleanup: vi.fn(),
    exportDiagnostics: vi.fn(),
    checkUpdate: vi.fn(),
    getServerStatus: vi.fn().mockResolvedValue(mockSnapshot.server_status),
    recommendAiSettings: vi.fn().mockResolvedValue(mockAiRec),
    onEvent: vi.fn().mockResolvedValue(() => {}),
  },
}));

describe("IS7MC Desktop UI", () => {
  it("renders Website-IS7MC hero, iOS Play, icon-only Settings, ShowcaseDeck tabs, and 3-column bar", async () => {
    render(<App />);
    await waitFor(() => expect(screen.getByText("CHƠI NGAY")).toBeInTheDocument());
    expect(screen.getByRole("heading", { name: "IS7MC CLIENT" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Phiên bản" })).toBeInTheDocument();

    const settingsBtn = screen.getByRole("button", { name: "Cài đặt" });
    expect(settingsBtn).toBeInTheDocument();
    expect(settingsBtn.textContent?.trim()).toBe("");

    expect(screen.getAllByText("play.is7mc.net").length).toBeGreaterThanOrEqual(1);
    expect(screen.getByRole("tab", { name: /01\. SẢNH CHÍNH/ })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: /02\. SKYBLOCK/ })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: /03\. SURVIVAL/ })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: /04\. TU TIÊN/ })).toBeInTheDocument();
  });

  it("hides Offline name field on Microsoft tab and shows it only on Offline tab", async () => {
    render(<App />);
    await waitFor(() => expect(screen.getByText("Chưa chọn tài khoản")).toBeInTheDocument());
    fireEvent.click(screen.getByText("Chưa chọn tài khoản"));

    expect(screen.getByRole("tab", { name: "Microsoft" })).toHaveAttribute("aria-selected", "true");
    expect(screen.queryByPlaceholderText(/Tên người chơi/)).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("tab", { name: "Offline" }));
    expect(screen.getByPlaceholderText(/Tên người chơi/)).toBeInTheDocument();

    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  });

  it("uses custom version listbox and shows security block warning for 1.21.4", async () => {
    render(<App />);
    await waitFor(() => expect(screen.getByRole("button", { name: "Phiên bản" })).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Phiên bản" }));

    const option1214 = screen.getByRole("option", { name: /1\.21\.4/ });
    fireEvent.click(option1214);
    expect(screen.getByText(/tạm khóa chế độ Online IS7MC/i)).toBeInTheDocument();
  });

  it("runs AI Điều chỉnh inside Settings modal, displays hardware specs, and applies generous preset", async () => {
    const { launcherApi } = await import("../api");
    render(<App />);
    await waitFor(() => expect(screen.getByRole("button", { name: "Cài đặt" })).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Cài đặt" }));

    expect(screen.getByRole("tab", { name: "Cơ bản" })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByText("12 chunks")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "AI Điều chỉnh" }));
    await waitFor(() =>
      expect(screen.getAllByText(/i7-1355U/).length).toBeGreaterThanOrEqual(1),
    );
    expect(launcherApi.recommendAiSettings).toHaveBeenCalledWith("p1");
    expect(screen.getAllByText(/Iris\(R\) Xe Graphics/).length).toBeGreaterThanOrEqual(1);

    fireEvent.click(screen.getByRole("button", { name: "Áp dụng đề xuất AI" }));
    await waitFor(() => expect(screen.getByText("14 chunks")).toBeInTheDocument());

    fireEvent.click(screen.getByRole("tab", { name: "Nâng cao" }));
    expect(screen.getAllByText(/Java 21/i).length).toBeGreaterThanOrEqual(1);

    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  });
});
