import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";

export const metadata: Metadata = {
  title: "PHANTOM NETWORK | Security Intelligence",
  description:
    "Defensive network telemetry, explainable detections and incident investigation in a controlled lab."
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
