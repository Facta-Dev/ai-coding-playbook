// <app> - the canonical failure state for a list/panel (PLAYBOOK_FRONTEND §7.1).
// Deliberately distinct from `Empty`: a fetch failure must read as an error with
// a way forward, never as "no data". Carries `role="alert"` so assistive tech
// announces the failure, plus a Retry affordance wired to the data layer.

import { type ReactNode } from "react";

export interface ErrorStateProps {
  readonly title?: ReactNode;
  readonly description?: ReactNode;
  /** Retry handler, typically the ViewModel's `load`. Omit to hide the button. */
  readonly onRetry?: () => void;
  readonly retryLabel?: string;
  readonly isRetrying?: boolean;
  readonly className?: string;
}

export function ErrorState({
  title = "Something went wrong",
  description = "We could not load this data. Check your connection and try again.",
  onRetry,
  retryLabel = "Try again",
  isRetrying = false,
  className = "",
}: ErrorStateProps) {
  return (
    <div role="alert" className={`error-state ${className}`.trim()}>
      <h2 className="error-state-title">{title}</h2>
      {description !== undefined && <p className="error-state-description">{description}</p>}
      {onRetry !== undefined && (
        <button type="button" className="error-state-retry" disabled={isRetrying} onClick={onRetry}>
          {isRetrying ? "Retrying..." : retryLabel}
        </button>
      )}
    </div>
  );
}
