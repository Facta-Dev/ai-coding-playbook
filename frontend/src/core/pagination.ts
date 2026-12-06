// <app> - core: pure pagination math (PLAYBOOK_FRONTEND §6.3).
//
// Offset/page pagination helpers shared by the SDK, the demo transport and
// the ViewModels. Pure and framework-free so they are unit-testable without a
// DOM or a network.

/** The slice of a dataset that belongs to one offset/page page. */
export function paginate<T>(items: readonly T[], page: number, pageSize: number): T[] {
  if (page < 1 || pageSize < 1) return [];
  const start = (page - 1) * pageSize;
  return items.slice(start, start + pageSize);
}

/** Whether a page is the last, given the total count (null = unknown). */
export function hasMorePages(page: number, pageSize: number, totalItems: number | null): boolean {
  if (totalItems === null) return true;
  if (pageSize <= 0) return false;
  return page * pageSize < totalItems;
}

/** The default rows per page, shared by the SDK/ViewModel/URL default. */
export const DEFAULT_PAGE_SIZE = 10;

/**
 * The windowed run of visible page numbers, centered on `page` (PLAYBOOK_FRONTEND
 * §6.3). Pure, so the pagination bar's windowing is unit-testable without a DOM.
 */
export function pageWindow(page: number, pageCount: number, windowSize = 5): number[] {
  if (pageCount <= windowSize) {
    return Array.from({ length: pageCount }, (_, i) => i + 1);
  }
  const half = Math.floor(windowSize / 2);
  let start = Math.max(1, page - half);
  const end = Math.min(pageCount, start + windowSize - 1);
  start = Math.max(1, end - windowSize + 1);
  return Array.from({ length: end - start + 1 }, (_, i) => start + i);
}

export interface PaginationUrlParams {
  readonly page: number;
  readonly pageSize: number;
}

/**
 * Parses `?page=2&pageSize=25` into a validated pair. Returns null when neither
 * param is present; a missing or invalid param falls back to 1 / DEFAULT_PAGE_SIZE.
 * Pure (accepts a search string), so the URL sync is testable without a DOM.
 */
export function parsePaginationParams(search: string): PaginationUrlParams | null {
  const params = new URLSearchParams(search);
  const pageRaw = params.get("page");
  const sizeRaw = params.get("pageSize");
  if (pageRaw === null && sizeRaw === null) return null;

  const page = pageRaw === null ? null : Number(pageRaw);
  const pageSize = sizeRaw === null ? null : Number(sizeRaw);

  return {
    page: page !== null && Number.isFinite(page) && page >= 1 ? Math.floor(page) : 1,
    pageSize: pageSize !== null && Number.isFinite(pageSize) && pageSize >= 1 ? Math.floor(pageSize) : DEFAULT_PAGE_SIZE,
  };
}
