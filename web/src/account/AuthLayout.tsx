import type { ReactNode } from "react";
import { CoordinateLogo } from "../ui/CoordinateLogo";
import { PageHeader } from "../ui/PageHeader";

export function AuthLayout({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main className="setup">
      <PageHeader kicker="Coordinate" title={title} art={<CoordinateLogo isLarge />} />
      {children}
    </main>
  );
}
