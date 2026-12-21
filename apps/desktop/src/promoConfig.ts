import backdropPromo from "./assets/backdrop-tutien.jpg";

export interface PromoBannerConfig {
  id: string;
  image: string;
  badgeVi: string;
  badgeEn: string;
  titleVi: string;
  titleEn: string;
  subtitleVi: string;
  subtitleEn: string;
  serverIp: string;
  websiteUrl: string;
  discordUrl: string;
}

/**
 * Cấu hình Bảng Quảng Cáo Server Minecraft IS7MC.
 * Khi bạn gửi ảnh banner quảng cáo chính thức ở lượt sau,
 * chỉ cần đặt ảnh vào `src/assets/promo-banner.webp` (hoặc `.jpg`)
 * và đổi dòng import phía trên sang ảnh đó.
 */
export const PROMO_BANNER: PromoBannerConfig = {
  id: "is7mc-main-promo",
  image: backdropPromo,
  badgeVi: "QUẢNG CÁO MÁY CHỦ",
  badgeEn: "SERVER SPOTLIGHT",
  titleVi: "IS7MC NETWORK",
  titleEn: "IS7MC NETWORK",
  subtitleVi: "SkyBlock · Survival · Tu Tiên · BoxPvP · Java & Bedrock",
  subtitleEn: "SkyBlock · Survival · Cultivation · BoxPvP · Java & Bedrock",
  serverIp: "is7mc.net",
  websiteUrl: "https://www.is7mc.net/",
  discordUrl: "https://discord.com/invite/is7mc",
};
