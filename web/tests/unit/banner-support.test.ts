import { bannerSupport } from "../../src/notifications/bannerSupport";
import type { BrowserAbilities } from "../../src/notifications/bannerSupport.types";

function browser(overrides: Partial<BrowserAbilities> = {}): BrowserAbilities {
  return { hasServiceWorker: true, hasPushManager: true, hasNotifications: true, permission: "default", isAppleMobile: false, isOpenedFromHomeScreen: false, ...overrides };
}

describe("whether this browser can show Coordinate's banners", () => {
  it("is ready on a computer browser that can show notifications", () => {
    expect(bannerSupport(browser())).toBe("ready");
  });

  it("asks iPhone people in Safari to add Coordinate to the Home Screen first", () => {
    expect(bannerSupport(browser({ isAppleMobile: true, hasPushManager: false }))).toBe("needs-home-screen");
  });

  it("is ready on an iPhone once Coordinate is opened from the Home Screen", () => {
    expect(bannerSupport(browser({ isAppleMobile: true, isOpenedFromHomeScreen: true }))).toBe("ready");
  });

  it("says when banners were blocked earlier, so people know where to allow them", () => {
    expect(bannerSupport(browser({ permission: "denied" }))).toBe("blocked");
  });

  it("says a browser without push can't show banners", () => {
    expect(bannerSupport(browser({ hasPushManager: false }))).toBe("unsupported");
  });
});
