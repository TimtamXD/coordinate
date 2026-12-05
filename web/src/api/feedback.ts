import type { FeedbackDraft, SentFeedback } from "../feedback/feedback.types";
import { request } from "./client";

export const feedbackApi = {
  mine: () => request<SentFeedback[]>("GET", "/api/feedback"),
  send: (draft: FeedbackDraft) => request<void>("POST", "/api/feedback", draft),
  remove: (feedbackId: string) => request<void>("DELETE", `/api/feedback/${encodeURIComponent(feedbackId)}`),
};
