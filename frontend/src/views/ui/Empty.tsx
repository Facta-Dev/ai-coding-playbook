// <app> - the empty state used across list views (PLAYBOOK_FRONTEND §7.1).
// Editorial: "nothing here" is a moment to set tone, never a bug.

import { type ReactNode } from "react";

export interface EmptyProps {
  readonly title: string;
  readonly description?: string;
  readonly action?: ReactNode;
  readonly className?: string;
}

export function Empty({ title, description, action, className = "" }: EmptyProps) {
  return (
    <div className={`empty-state ${className}`.trim()}>
      <h2 className="empty-state-title">{title}</h2>
      {description !== undefined && <p className="empty-state-description">{description}</p>}
      {action !== undefined && <div className="empty-state-action">{action}</div>}
    </div>
  );
}
