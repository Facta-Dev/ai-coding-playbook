// <app> - pagination math tests (PLAYBOOK_FRONTEND §6.3). Pure, no DOM, no
// network: the offset slice, the has-more predicate, the chip window and the
// URL param parser.
import { describe, expect, it } from "vitest";
import {
  DEFAULT_PAGE_SIZE,
  hasMorePages,
  pageWindow,
  paginate,
  parsePaginationParams,
} from "../../../src/core/pagination";

describe("paginate", () => {
  const items = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

  it("slices the first page", () => {
    expect(paginate(items, 1, 5)).toEqual([1, 2, 3, 4, 5]);
  });

  it("slices a middle page", () => {
    expect(paginate(items, 2, 5)).toEqual([6, 7, 8, 9, 10]);
  });

  it("returns the partial tail on the last page", () => {
    expect(paginate(items, 3, 5)).toEqual([11]);
  });

  it("returns an empty slice for a page past the end", () => {
    expect(paginate(items, 9, 5)).toEqual([]);
  });

  it("returns an empty slice for a non-positive page or size", () => {
    expect(paginate(items, 0, 5)).toEqual([]);
    expect(paginate(items, 1, 0)).toEqual([]);
  });
});

describe("hasMorePages", () => {
  it("is false on the last page", () => {
    expect(hasMorePages(3, 5, 11)).toBe(false);
  });

  it("is true before the last page", () => {
    expect(hasMorePages(2, 5, 11)).toBe(true);
  });

  it("is true when the total is unknown (null)", () => {
    expect(hasMorePages(1, 5, null)).toBe(true);
  });

  it("is false for a zero page size", () => {
    expect(hasMorePages(1, 0, 10)).toBe(false);
  });
});

describe("pageWindow", () => {
  it("returns every page when the count fits the window", () => {
    expect(pageWindow(1, 3)).toEqual([1, 2, 3]);
  });

  it("centers the window on the current page", () => {
    expect(pageWindow(25, 50)).toEqual([23, 24, 25, 26, 27]);
  });

  it("clamps the window at the start", () => {
    expect(pageWindow(1, 50)).toEqual([1, 2, 3, 4, 5]);
  });

  it("clamps the window at the end", () => {
    expect(pageWindow(50, 50)).toEqual([46, 47, 48, 49, 50]);
  });
});

describe("parsePaginationParams", () => {
  it("returns null when neither param is present", () => {
    expect(parsePaginationParams("")).toBeNull();
    expect(parsePaginationParams("?q=ada")).toBeNull();
  });

  it("parses a valid page and pageSize", () => {
    expect(parsePaginationParams("?page=2&pageSize=25")).toEqual({ page: 2, pageSize: 25 });
  });

  it("falls back on a missing or invalid param", () => {
    expect(parsePaginationParams("?page=3")).toEqual({ page: 3, pageSize: DEFAULT_PAGE_SIZE });
    expect(parsePaginationParams("?page=abc&pageSize=25")).toEqual({ page: 1, pageSize: 25 });
    expect(parsePaginationParams("?page=0")).toEqual({ page: 1, pageSize: DEFAULT_PAGE_SIZE });
  });
});
