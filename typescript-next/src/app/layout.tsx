import "./globals.css";
import type { Metadata } from "next";

export const metadata: Metadata = {
    title: "XQ Next",
    description: "XQ Protocol implementation with Next.js",
};

export default function RootLayout({
    children,
}: {
    children: React.ReactNode;
}) {
    return (
        <html lang="ja">
            <body>{children}</body>
        </html>
    );
}
