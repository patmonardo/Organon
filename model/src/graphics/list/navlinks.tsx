"use client";

import { Fragment } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { cn } from "../lib/utils";

/**
 * NavItem - A navigation menu item
 */
export interface NavItem {
  name: string;
  href: string;
  icon?: React.ComponentType<{ className?: string }>;
  disabled?: boolean;
  section?: string;
}

/**
 * NavLinksProps - Configuration for navigation links
 */
export interface NavLinksProps {
  items: NavItem[];
  variant?: "vertical" | "horizontal";
  size?: "sm" | "md" | "lg";
  className?: string;
}

/**
 * NavLinksRenderer - Renders navigation links with active state
 */
export function NavLinksRenderer({
  items,
  variant = "vertical",
  size = "md",
  className,
}: NavLinksProps) {
  const pathname = usePathname();

  // Size classes
  const sizeClasses = {
    sm: "text-sm py-1 px-2",
    md: "text-base py-2 px-3",
    lg: "text-lg py-3 px-4",
  }[size];

  // Icon sizing
  const iconSizeClass = {
    sm: "w-4 h-4",
    md: "w-5 h-5",
    lg: "w-6 h-6",
  }[size];

  const layoutClasses = variant === "vertical"
    ? "flex-col space-y-2"
    : "flex-row space-x-4";

  // The most specific section owns a nested page, such as /contacts/42/edit.
  const active = items
    .filter(item => !item.disabled && (pathname === item.href || pathname.startsWith(item.href + "/")))
    .sort((a, b) => b.href.length - a.href.length)[0];

  return (
    <nav aria-label="Main" className={cn("flex", layoutClasses, className)}>
      {items.map((item, index) => {
        const LinkIcon = item.icon;
        const classes = cn(
          "flex items-center gap-2 rounded-lg font-medium transition-colors",
          variant === "vertical" && "w-full",
          sizeClasses,
          item.disabled ? "opacity-60" : item === active
            ? "bg-blue-100/80 text-blue-800"
            : "text-slate-600 hover:bg-slate-200/70 hover:text-slate-950"
        );
        const content = <>
          {LinkIcon && <LinkIcon className={iconSizeClass} />}
          <span>{item.name}</span>
        </>;
        const target = item.disabled ? (
          <span aria-disabled="true" className={classes}>{content}</span>
        ) : (
          <Link href={item.href} className={classes}
            aria-current={item === active ? "page" : undefined}>
            {content}
          </Link>
        );
        return <Fragment key={item.href}>
          {variant === "vertical" && item.section && item.section !== items[index - 1]?.section && (
            <h2 className="px-3 pb-1 pt-3 text-xs font-semibold uppercase tracking-wider text-slate-500">
              {item.section}
            </h2>
          )}
          {target}
        </Fragment>;
      })}
    </nav>
  );
}

/**
 * Default navigation items for common dashboard
 */
export const defaultNavItems: NavItem[] = [
  {
    name: "Home",
    href: "/",
    icon: (props) => (
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        {...props}
      >
        <path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
        <polyline points="9 22 9 12 15 12 15 22" />
      </svg>
    ),
  },
  {
    name: "Dashboard",
    href: "/dashboard",
    icon: (props) => (
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        {...props}
      >
        <rect width="7" height="9" x="3" y="3" rx="1" />
        <rect width="7" height="5" x="14" y="3" rx="1" />
        <rect width="7" height="9" x="14" y="12" rx="1" />
        <rect width="7" height="5" x="3" y="16" rx="1" />
      </svg>
    ),
  },
  {
    name: "Invoices",
    href: "/invoices",
    icon: (props) => (
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        {...props}
      >
        <path d="M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z" />
        <polyline points="14 2 14 8 20 8" />
      </svg>
    ),
  },
  {
    name: "Customers",
    href: "/customers",
    icon: (props) => (
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        {...props}
      >
        <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
        <circle cx="9" cy="7" r="4" />
        <path d="M22 21v-2a4 4 0 0 0-3-3.87" />
        <path d="M16 3.13a4 4 0 0 1 0 7.75" />
      </svg>
    ),
  },
];

