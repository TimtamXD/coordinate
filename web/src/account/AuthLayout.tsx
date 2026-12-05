import type { ReactNode } from "react";
import { HouseDoodle } from "../ui/Icons";
import { PageHeader } from "../ui/PageHeader";

export function AuthLayout({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main className="setup">
      <PageHeader kicker="Coordinate" title={title} art={<HouseDoodle />} />
      {children}
    </main>
  );
}
