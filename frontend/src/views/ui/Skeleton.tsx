// <app> - loading placeholders (PLAYBOOK_FRONTEND §7.1). Decorative: every
// shimmer is `aria-hidden`, and the row count is tied to the page size to avoid
// layout shift on resolve.

import { type HTMLAttributes } from "react";

export function Skeleton({ className = "", ...props }: HTMLAttributes<HTMLDivElement>) {
  return <div className={`skeleton ${className}`.trim()} aria-hidden {...props} />;
}

export interface TableSkeletonProps {
  /** Number of skeleton rows; tie to the expected page size to avoid shift. */
  readonly rows?: number;
  /** Number of columns to mirror the loaded table's shape. */
  readonly columns?: number;
  readonly className?: string;
}

export function TableSkeleton({ rows = 8, columns = 4, className = "" }: TableSkeletonProps) {
  return (
    <div className={`table-skeleton ${className}`.trim()} aria-hidden="true">
      {Array.from({ length: rows }, (_, rowIndex) => (
        <div key={`row-${rowIndex}`} className="table-skeleton-row">
          {Array.from({ length: columns }, (_, colIndex) => (
            <Skeleton key={`cell-${rowIndex}-${colIndex}`} className="table-skeleton-cell" />
          ))}
        </div>
      ))}
    </div>
  );
}
