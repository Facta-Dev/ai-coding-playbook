// <app> - ViewModel: the shared SdkError -> view-state mapping.
//
// Every ViewModel translates the typed SdkError into a UiStatus and a message
// key; the View resolves the key through the per-page translation hook. This
// mapping lives once so the status union and the message keys stay consistent
// across the landings/auth/user/admin ViewModels.
import { type SdkError, type UiStatus } from "../core/types";

export function statusFromSdkError(error: SdkError): UiStatus {
  switch (error.kind) {
    case "forbidden":
      return "forbidden";
    case "not-found":
      return "not-found";
    case "network":
      return "offline";
    default:
      return "error";
  }
}

export function messageKeyFromSdkError(error: SdkError): string {
  switch (error.kind) {
    case "unauthenticated":
      return "error.unauthenticated";
    case "forbidden":
      return "error.forbidden";
    case "not-found":
      return "error.not-found";
    case "conflict":
      return "error.conflict";
    case "validation":
      return "error.validation";
    case "rate-limited":
      return "error.rate-limited";
    case "network":
      return "error.network";
    case "server":
      return "error.server";
    case "contract":
      // A malformed response is indistinguishable from a server failure from the
      // client's side; reuse the generic key so no new locale string is needed.
      return "error.server";
  }
}
