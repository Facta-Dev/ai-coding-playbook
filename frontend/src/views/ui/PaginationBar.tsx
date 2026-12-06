// <app> - consistent pagination (PLAYBOOK_FRONTEND §6.3): visible range text,
// windowed numbered chips (5 at a time) with an ellipsis, prev/next, a page-size
// selector and disabled controls while loading. Every visible and announced
// string is overridable so a page can supply translated copy; the defaults are
// sensible English.

import { pageWindow } from "../../core/pagination";

export interface PaginationBarLabels {
  readonly showing: (start: number, end: number, total: number) => string;
  readonly prev: string;
  readonly next: string;
  readonly pageSize: string;
  readonly nav: string;
}

const PAGE_SIZES = [10, 25, 50, 100] as const;

const DEFAULT_LABELS: PaginationBarLabels = {
  showing: (start, end, total) => `Showing ${start}-${end} of ${total}`,
  prev: "Previous",
  next: "Next",
  pageSize: "Per page",
  nav: "Pagination",
};

export interface PaginationBarProps {
  readonly page: number;
  readonly pageSize: number;
  readonly totalItems: number;
  readonly hasNext: boolean;
  readonly isLoading: boolean;
  readonly onPage: (page: number) => void;
  readonly onPageSize: (pageSize: number) => void;
  readonly labels?: PaginationBarLabels;
}

export function PaginationBar(props: PaginationBarProps) {
  const { page, pageSize, totalItems, hasNext, isLoading, onPage, onPageSize } = props;
  const labels = props.labels ?? DEFAULT_LABELS;

  const pageCount = Math.max(1, Math.ceil(totalItems / pageSize));
  const start = totalItems === 0 ? 0 : (page - 1) * pageSize + 1;
  const end = Math.min(page * pageSize, totalItems);
  const prevDisabled = isLoading || page <= 1;
  const nextDisabled = isLoading || !hasNext;
  const pages = pageWindow(page, pageCount);

  // The select is fixed to PAGE_SIZES; when the URL injects a non-listed size,
  // append it so the control still shows the live value.
  const sizes: readonly number[] = (PAGE_SIZES as readonly number[]).includes(pageSize)
    ? PAGE_SIZES
    : [...PAGE_SIZES, pageSize].sort((a, b) => a - b);

  return (
    <nav className="pagination-bar" aria-label={labels.nav}>
      <span className="pagination-range" aria-live="polite">
        {labels.showing(start, end, totalItems)}
      </span>

      <div className="pagination-controls">
        <button type="button" disabled={prevDisabled} onClick={() => onPage(page - 1)} aria-label={labels.prev}>
          {labels.prev}
        </button>

        {pages[0] !== 1 && (
          <span className="pagination-ellipsis" aria-hidden="true">
            ...
          </span>
        )}

        {pages.map((p) => (
          <button
            key={p}
            type="button"
            className={p === page ? "pagination-page pagination-page--active" : "pagination-page"}
            aria-current={p === page ? "page" : undefined}
            aria-label={`Page ${p}`}
            disabled={isLoading}
            onClick={() => onPage(p)}
          >
            {p}
          </button>
        ))}

        {pages[pages.length - 1] !== pageCount && (
          <span className="pagination-ellipsis" aria-hidden="true">
            ...
          </span>
        )}

        <button type="button" disabled={nextDisabled} onClick={() => onPage(page + 1)} aria-label={labels.next}>
          {labels.next}
        </button>

        <select
          value={pageSize}
          disabled={isLoading}
          aria-label={labels.pageSize}
          onChange={(event) => onPageSize(Number(event.target.value))}
        >
          {sizes.map((size) => (
            <option key={size} value={size}>
              {size}
            </option>
          ))}
        </select>
      </div>

      <span className="pagination-count">{`${page} / ${pageCount}`}</span>
    </nav>
  );
}
