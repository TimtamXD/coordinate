import { Avatar } from "./Avatar";
import { useAvatarBook } from "./avatarBook";
import { actorLooks } from "./avatarLooks";
import type { Actor } from "./avatar.types";

export function ActorAvatar({ actor }: { actor: Actor }) {
  const looks = actorLooks(useAvatarBook(), actor);
  if (!looks.badge) return <Avatar look={looks.main} />;
  return (
    <span className="avatar-pair" aria-hidden="true">
      <Avatar look={looks.main} />
      <span className="avatar-pair-badge"><Avatar look={looks.badge} size="small" /></span>
    </span>
  );
}
