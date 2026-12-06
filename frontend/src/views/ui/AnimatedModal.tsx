// <app> - animated modal (PLAYBOOK_FRONTEND §6.4): AnimatePresence + motion
// with opacity/transform only, focus trap/restore via useDialogFocus, Escape
// and backdrop close. Honors prefers-reduced-motion through useReducedMotion.
import { useRef, type ReactNode } from "react";
import { AnimatePresence, motion, useReducedMotion, type Transition } from "motion/react";
import { useDialogFocus } from "./useDialogFocus";

export interface AnimatedModalProps {
  readonly open: boolean;
  readonly onClose: () => void;
  readonly titleId: string;
  readonly title: string;
  readonly children: ReactNode;
}

export function AnimatedModal({ open, onClose, titleId, title, children }: AnimatedModalProps) {
  const panelRef = useRef<HTMLDivElement>(null);
  const reduce = useReducedMotion();
  useDialogFocus(panelRef, open, onClose);

  const overlayTransition: Transition = { duration: reduce ? 0 : 0.18 };
  const panelTransition: Transition = reduce
    ? { duration: 0 }
    : { type: "spring", stiffness: 360, damping: 28 };

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          className="modal-overlay"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={overlayTransition}
          onClick={onClose}
        >
          <motion.div
            ref={panelRef}
            role="dialog"
            aria-modal="true"
            aria-labelledby={titleId}
            className="modal-panel"
            initial={{ opacity: 0, scale: 0.96, y: 8 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.97, y: 6 }}
            transition={panelTransition}
            onClick={(event) => event.stopPropagation()}
          >
            <div className="modal-header">
              <h2 id={titleId} className="modal-title">
                {title}
              </h2>
              <button type="button" className="modal-close" onClick={onClose} aria-label="Close">
                <span aria-hidden="true">&#215;</span>
              </button>
            </div>
            {children}
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
