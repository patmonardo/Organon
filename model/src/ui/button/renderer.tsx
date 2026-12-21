"use client";

import type { ReactNode } from "react";
import * as Tooltip from "@radix-ui/react-tooltip";
import Link from "next/link";
import { useRouter } from "next/navigation";
import type { ButtonControl } from "@graphics/schema/button";
import {
  PencilIcon,
  TrashIcon,
  PlusIcon,
  EyeIcon,
  CogIcon,
} from "@heroicons/react/24/outline";

/**
 * ButtonRenderer - Client Component
 * Handles client-side rendering, events, and browser APIs
 */
export function ButtonRenderer({ shape }: { shape: ButtonControl }) {
  const router = useRouter();
  const {
    variant,
    icon,
    label,
    href,
    onClick,
    disabled,
    confirmMessage,
    refreshAfterAction,
    srOnly,
    customClass,
    iconSource,
  } = shape;

  // Handle icon selection
  const iconElement = getIconElement(icon, iconSource);

  // Handle click with confirmation if needed
  const handleClick = async (e: React.MouseEvent) => {
    if (!onClick) return;

    if (confirmMessage && !window.confirm(confirmMessage)) {
      e.preventDefault();
      return;
    }

    await onClick(e);

    if (refreshAfterAction) {
      router.refresh();
    }
  };

  const variants = {
    primary: "bg-action text-white hover:bg-action-hover",
    secondary: "text-ink hover:bg-gray-100",
    ghost: "border-transparent text-ink hover:bg-gray-100",
    danger: "text-danger hover:bg-red-50 hover:text-danger-hover",
  };
  const classes = customClass || [
    "inline-flex items-center justify-center gap-2 rounded-md border p-2",
    variants[variant],
    disabled && "opacity-50 cursor-not-allowed",
  ].filter(Boolean).join(" ");

  const content = (
    <>
      {srOnly ? <span className="sr-only">{label}</span> : label}
      {iconElement}
    </>
  );
  const control = href && !disabled ? (
    <Link href={href} className={classes}>{content}</Link>
  ) : (
    <button type="button" className={classes} onClick={handleClick} disabled={disabled}>
      {content}
    </button>
  );

  if (!srOnly || disabled) return control;
  return (
    <Tooltip.Provider delayDuration={350}>
      <Tooltip.Root>
        <Tooltip.Trigger asChild>{control}</Tooltip.Trigger>
        <Tooltip.Portal>
          <Tooltip.Content sideOffset={6} className="z-50 rounded-md bg-ink px-2 py-1 text-xs text-white shadow-md">
            {label}
            <Tooltip.Arrow className="fill-ink" />
          </Tooltip.Content>
        </Tooltip.Portal>
      </Tooltip.Root>
    </Tooltip.Provider>
  );
}

/**
 * Helper to get the appropriate icon component
 */
function getIconElement(icon?: string, source = "heroicons"): ReactNode {
  if (!icon) return null;

  if (source === "heroicons") {
    const props = { className: "w-5" };
    switch (icon) {
      case "pencil":
        return <PencilIcon {...props} />;
      case "trash":
        return <TrashIcon {...props} />;
      case "plus":
        return <PlusIcon {...props} />;
      case "eye":
        return <EyeIcon {...props} />;
      case "cog":
        return <CogIcon {...props} />; // Add this line
      default:
        return null;
    }
  }

  // Custom icon handling
  return <span className={`icon icon-${icon} mr-2`} aria-hidden="true" />;
}
