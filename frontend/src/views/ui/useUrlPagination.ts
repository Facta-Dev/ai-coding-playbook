// <app> - keep page/pageSize in the URL search params so a list survives a
// refresh and the back button, without a router dependency (PLAYBOOK_FRONTEND
// §6.3). Pure URL parse lives in core/pagination.ts; this hook only bridges
// window/history to the ViewModel's page commands. A no-op on the server.

import { useEffect, useRef } from "react";

import { parsePaginationParams } from "../../core/pagination";

export function useUrlPagination(
  page: number,
  pageSize: number,
  onPageChange: (page: number) => void,
  onPageSizeChange: (pageSize: number) => void,
): void {
  // Latest-value refs so the popstate listener never reads a stale closure.
  const current = useRef({ page, pageSize });
  current.current = { page, pageSize };
  const handlers = useRef({ onPageChange, onPageSizeChange });
  handlers.current = { onPageChange, onPageSizeChange };

  // Apply URL params on mount and on back/forward navigation.
  useEffect(() => {
    if (typeof window === "undefined") return;
    const apply = () => {
      const parsed = parsePaginationParams(window.location.search);
      if (parsed === null) return;
      const { page: p, pageSize: s } = current.current;
      if (parsed.page !== p) handlers.current.onPageChange(parsed.page);
      if (parsed.pageSize !== s) handlers.current.onPageSizeChange(parsed.pageSize);
    };
    apply();
    window.addEventListener("popstate", apply);
    return () => window.removeEventListener("popstate", apply);
  }, []);

  // Mirror state back to the URL (replaceState: no history entry, so a page
  // turn never spams the back stack). Skip the first write so a clean URL is
  // not polluted on mount.
  const firstWrite = useRef(true);
  useEffect(() => {
    if (typeof window === "undefined") return;
    if (firstWrite.current) {
      firstWrite.current = false;
      return;
    }
    const url = new URL(window.location.href);
    url.searchParams.set("page", String(page));
    url.searchParams.set("pageSize", String(pageSize));
    window.history.replaceState(null, "", url);
  }, [page, pageSize]);
}
