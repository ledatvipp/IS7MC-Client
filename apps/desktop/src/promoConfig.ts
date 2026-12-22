import skyblockPromo from "./assets/promo-skyblock.webp";
import tutienPromo from "./assets/promo-tu-tien.webp";

export interface PromoBannerConfig {
  id: string;
  images: readonly [string, string];
  networkName: string;
  subtitleVi: string;
  subtitleEn: string;
  serverIp: string;
  websiteUrl: string;
  discordUrl: string;
}

// Ảnh minh họa luân phiên của bảng quảng cáo IS7MC.
export const PROMO_BANNER: PromoBannerConfig = {
  id: "is7mc-main-promo",
  images: [skyblockPromo, tutienPromo],
  networkName: "IS7MC NETWORK",
  subtitleVi: "SkyBlock · Survival · Tu Tiên · BoxPvP · Java & Bedrock",
  subtitleEn: "SkyBlock · Survival · Cultivation · BoxPvP · Java & Bedrock",
  serverIp: "is7mc.net",
  websiteUrl: "https://www.is7mc.net/",
  discordUrl: "https://discord.com/invite/is7mc",
};
