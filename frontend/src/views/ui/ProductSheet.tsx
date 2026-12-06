// <app> - bottom-center product sheet (PLAYBOOK_FRONTEND premium landing).
// Ports the facta_frontend ProductSheet contract onto the kit's own motion +
// useDialogFocus primitives, so no react-modal-sheet dependency is added: a
// 40rem bottom sheet, full-bleed 10:4 banner, hook/value/proof copy with a
// description fallback, and Close / View more / Buy actions. The 40rem cap,
// the 10:4 banner and the pill button chrome live in styles.css
// (.product-sheet, .product-sheet-banner, .product-sheet-actions); this file
// wires the structure, the slide animation and the dialog a11y.
import { useId, useRef } from "react";
import { AnimatePresence, motion, useReducedMotion, type Transition } from "motion/react";
import { useDialogFocus } from "./useDialogFocus";
import { SmartImage } from "./SmartImage";

export interface ProductSheetLabels {
  readonly close: string;
  readonly viewMore: string;
  readonly buy: string;
}

export interface ProductSheetProps {
  readonly isOpen: boolean;
  readonly onClose: () => void;
  readonly image?: string;
  readonly title?: string;
  readonly hook?: string;
  readonly value?: string;
  readonly proof?: string;
  readonly description?: string;
  readonly href?: string;
  readonly contact?: string;
  readonly labels: ProductSheetLabels;
}

export function ProductSheet(props: ProductSheetProps) {
  const {
    isOpen,
    onClose,
    image,
    title,
    hook,
    value,
    proof,
    description,
    href,
    contact,
    labels,
  } = props;

  const titleId = useId();
  const panelRef = useRef<HTMLDivElement>(null);
  const reduce = useReducedMotion();
  useDialogFocus(panelRef, isOpen, onClose);

  // Slide the sheet up from the bottom edge (translateY only; horizontal
  // centering is done by .product-sheet's auto margins, never a transform).
  const overlayTransition: Transition = { duration: reduce ? 0 : 0.18 };
  const sheetTransition: Transition = reduce
    ? { duration: 0 }
    : { type: "spring", stiffness: 360, damping: 28 };

  // description is a fallback used only when the enriched hook/value/proof
  // copy is absent (the reference's ProductSheet contract).
  const showDescription = !hook && !value && !proof && Boolean(description);

  return (
    <AnimatePresence>
      {isOpen && (
        <motion.div
          className="sheet-backdrop"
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
            className="product-sheet"
            initial={{ y: "100%" }}
            animate={{ y: 0 }}
            exit={{ y: "100%" }}
            transition={sheetTransition}
            onClick={(event) => event.stopPropagation()}
          >
            <span className="product-sheet-handle" aria-hidden="true" />
            {image ? (
              <div className="product-sheet-banner">
                <SmartImage src={image} alt={title ?? ""} width={1200} height={480} loading="eager" />
              </div>
            ) : null}
            <div className="product-sheet-content">
              {title ? (
                <h2 id={titleId} className="product-sheet-title">
                  {title}
                </h2>
              ) : null}
              {hook ? <p className="product-sheet-hook">{hook}</p> : null}
              {value ? <p className="product-sheet-value">{value}</p> : null}
              {proof ? <p className="product-sheet-proof">{proof}</p> : null}
              {showDescription ? <p className="product-sheet-value">{description}</p> : null}
              <div className="product-sheet-actions">
                <button type="button" className="product-sheet-close" onClick={onClose}>
                  {labels.close}
                </button>
                {href ? (
                  <a
                    className="product-sheet-view"
                    href={href}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    {labels.viewMore}
                  </a>
                ) : null}
                {contact ? (
                  <a
                    className="product-sheet-buy"
                    href={contact}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    {labels.buy}
                  </a>
                ) : null}
              </div>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
