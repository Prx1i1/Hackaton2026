import { useEffect, type ReactNode } from "react";
import "./Dialog.css";

type DialogProps = {
  title: string;
  onClose: () => void;
  children: ReactNode;
  panelClassName?: string;
};

export function Dialog({
  title,
  onClose,
  children,
  panelClassName = "",
}: DialogProps) {
  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") onClose();
    }

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onClose]);

  return (
    <div
      className="dialog-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <section
        aria-labelledby="dialog-title"
        aria-modal="true"
        className={`dialog-panel ${panelClassName}`}
        role="dialog"
      >
        <div className="dialog-heading">
          <h2 id="dialog-title">{title}</h2>
          <button
            aria-label="Close dialog"
            className="dialog-close"
            onClick={onClose}
            type="button"
          >
            ×
          </button>
        </div>
        {children}
      </section>
    </div>
  );
}
