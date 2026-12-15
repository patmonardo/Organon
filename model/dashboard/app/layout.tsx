import type { ReactNode } from "react";
import "./globals.css";

export const metadata = {
  title: "Organon Dashboard",
  description: "Run graph algorithms, monitor jobs, and inspect Organon forms and records.",
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body className="min-h-screen bg-gray-50 text-slate-900">{children}</body>
    </html>
  );
}

