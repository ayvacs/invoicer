import type { NextConfig } from "next";

const isPagesExport = process.env.PAGES_EXPORT === "true";
const pagesPath = process.env.PAGES_BASE_PATH || undefined;


// ==================================================
// Default configuration for Next.js
const defaultConfig: NextConfig = {
    experimental: {
        agentFeedback: false,
        agentUpgrade: false
    },
    agentRules: false,
    turbopack: {
        rules: {
            "*.css": {
                loaders: ["@tailwindcss/turbopack"],
                as: "*.css",
            },
        },
    },
};


// ==================================================
// GitHub Pages config (overwrites defaults)
const pagesConfig: NextConfig = {
    output: "export",
    basePath: pagesPath,
    images: {
        unoptimized: true
    },
};


// ==================================================
// Local build + deploy config (overwrites defaults)
const appConfig: NextConfig = {
    cacheComponents: true,
    partialPrefetching: true,
};


// ==================================================
// Build and return final configuration
const nextConfig: NextConfig = {};
Object.assign(nextConfig, defaultConfig, isPagesExport
    ? pagesConfig
    : appConfig);

export default nextConfig;