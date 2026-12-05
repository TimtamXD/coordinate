import { request } from "./client";
import type { RegionAdvice } from "./hosting.types";

export const hosting = {
  regionAdvice: () => request<RegionAdvice | null>("GET", "/api/hosting/region"),
};
