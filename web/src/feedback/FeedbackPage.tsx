import { feedbackApi } from "../api/feedback";
import { useResource } from "../api/useResource";
import { BackButton } from "../navigation/BackButton";
import { PageHeader } from "../ui/PageHeader";
import { FeedbackForm } from "./FeedbackForm";
import { SentFeedbackList } from "./SentFeedbackList";

export function FeedbackPage() {
  const sent = useResource(feedbackApi.mine);
  return (
    <>
      <BackButton />
      <PageHeader kicker="Feedback" title="Send feedback" />
      <div className="panels">
        <FeedbackForm onSent={sent.reload} />
        <SentFeedbackList sent={sent.value ?? []} onChanged={sent.reload} />
      </div>
    </>
  );
}
