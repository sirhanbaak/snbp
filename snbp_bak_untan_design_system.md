---
name: "SNBP BAK UNTAN"
description: "Bento & Command Bar design system for Biro Akademik dan Kemahasiswaan Universitas Tanjungpura (SNBP BAK UNTAN), pairing cool-slate surfaces with elevated white bento cards, vibrant cobalt/mint/violet accents, and Plus Jakarta Sans + JetBrains Mono typography."
---

## Overview

SNBP BAK UNTAN is the subject-mapping portal (*Portal Pemetaan Mapel SNBP*) used by academic administrators and program study operators at Biro Akademik dan Kemahasiswaan Universitas Tanjungpura (BAK UNTAN). This edition adopts the **Bento & Command Bar** visual language: crisp cool-slate surfaces (`#F4F6FB`) frame elevated white bento cards (`#FFFFFF`) with `16px`–`20px` rounded geometry, a sticky Top-Nav Command Bar (`⌘K`), and high-contrast multi-hue accents—Cobalt (`#1D4ED8`), Mint (`#0F766E`), Violet (`#6D28D9`), and Amber (`#B45309`)—so key metrics, status pills, and subject-weighting distributions pop with energetic clarity.

## Colors

The palette pairs Cobalt (`#1D4ED8`) with Mint (`#0F766E`), Crimson Berry (`#8E0026`), Violet (`#6D28D9`), and Amber (`#B45309`) semantic accents over cool-slate surfaces (`#F4F6FB`).

```yaml
colors:
  success: "#0F766E"
  on-success: "#FFFFFF"
  success-container: "#CCFBF1"
  on-success-container: "#0F5149"
  warning: "#B45309"
  on-warning: "#FFFFFF"
  warning-container: "#FEF3C7"
  on-warning-container: "#78350F"
  violet: "#6D28D9"
  on-violet: "#FFFFFF"
  violet-container: "#EDE9FE"
  on-violet-container: "#4C1D95"
  light:
    primary: "#1D4ED8"
    on-primary: "#FFFFFF"
    primary-container: "#EFF6FF"
    on-primary-container: "#1D4ED8"
    secondary: "#0F766E"
    on-secondary: "#FFFFFF"
    secondary-container: "#CCFBF1"
    on-secondary-container: "#0F5149"
    tertiary: "#8E0026"
    on-tertiary: "#FFFFFF"
    tertiary-container: "#FFE4E6"
    on-tertiary-container: "#881337"
    error: "#BA1A1A"
    on-error: "#FFFFFF"
    error-container: "#FFDAD6"
    on-error-container: "#93000A"
    background: "#F4F6FB"
    on-background: "#0F172A"
    surface: "#F4F6FB"
    surface-dim: "#E2E8F0"
    surface-bright: "#FFFFFF"
    surface-container-lowest: "#FFFFFF"
    surface-container-low: "#F4F6FB"
    surface-container: "#EDF1F8"
    surface-container-high: "#E2E8F0"
    surface-container-highest: "#CBD5E1"
    on-surface: "#0F172A"
    surface-variant: "#E2E8F0"
    on-surface-variant: "#475569"
    outline: "#64748B"
    outline-variant: "#E2E8F0"
    inverse-surface: "#0F172A"
    inverse-on-surface: "#F8FAFC"
    inverse-primary: "#93C5FD"
  dark:
    primary: "#B7C4FF"
    on-primary: "#002682"
    primary-container: "#1D4ED8"
    on-primary-container: "#CAD3FF"
    secondary: "#6BD8CB"
    on-secondary: "#003732"
    secondary-container: "#29A195"
    on-secondary-container: "#001D1A"
    tertiary: "#FFB3B6"
    on-tertiary: "#68001A"
    tertiary-container: "#BA0035"
    on-tertiary-container: "#FFC7C9"
    error: "#FFB4AB"
    on-error: "#690005"
    error-container: "#93000A"
    on-error-container: "#FFDAD6"
    background: "#11131B"
    on-background: "#E2E1ED"
    surface: "#11131B"
    surface-dim: "#11131B"
    surface-bright: "#373942"
    surface-container-lowest: "#0C0E16"
    surface-container-low: "#1A1B23"
    surface-container: "#1E1F27"
    surface-container-high: "#282932"
    surface-container-highest: "#33343D"
    on-surface: "#E2E1ED"
    surface-variant: "#434655"
    on-surface-variant: "#C4C5D7"
    outline: "#8E90A0"
    outline-variant: "#434655"
    inverse-surface: "#E2E1ED"
    inverse-on-surface: "#2E3039"
    inverse-primary: "#2151DA"
```

## Typography

**Plus Jakarta Sans** anchors both institutional headings and body copy with crisp, contemporary geometric proportions. **JetBrains Mono** renders NIP identifiers, subject codes (*kode mapel*), study program codes, command shortcuts (`⌘K`), and tabular metrics.

```yaml
typography:
  display-lg:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 36px
    fontWeight: 700
    lineHeight: 44px
    letterSpacing: -0.5px
  display-lg-mobile:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 28px
    fontWeight: 700
    lineHeight: 36px
    letterSpacing: -0.25px
  headline-lg:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 28px
    fontWeight: 700
    lineHeight: 36px
    letterSpacing: -0.25px
  headline-md:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 22px
    fontWeight: 700
    lineHeight: 28px
    letterSpacing: 0px
  title-lg:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 18px
    fontWeight: 700
    lineHeight: 24px
    letterSpacing: 0px
  title-md:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 16px
    fontWeight: 600
    lineHeight: 22px
    letterSpacing: 0px
  body-lg:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 16px
    fontWeight: 400
    lineHeight: 24px
    letterSpacing: 0px
  body-md:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 20px
    letterSpacing: 0px
  body-sm:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0.1px
  label-lg:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: 0.1px
  label-md:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 12px
    fontWeight: 600
    lineHeight: 16px
    letterSpacing: 0.25px
  label-sm:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 11px
    fontWeight: 600
    lineHeight: 16px
    letterSpacing: 0.3px
  mono-md:
    fontFamily: "JetBrains Mono"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "JetBrains Mono"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    letterSpacing: 0px
```

## Layout & Spacing

Desktop-first administrative workstation (`1280px+`) using a **Top-Nav Command Bar** (`max-w-6xl` centered container) paired with an asymmetric **Bento Grid** for KPIs and a master-detail or structured workspace below. Authentication views use a centered single-card frame over the `#F4F6FB` cool-slate canvas. A strict `4px` base unit (`8px` primary step) governs all internal padding and section gaps.

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 16px
  gutter-lg: 24px
  gutter-xl: 32px
  section: 40px
  page-margin: 32px
```

## Elevation & Depth

**Pop-Up Ambient Shadows + Crisp Tonal Layers.** Primary cards and interactive panels lift off the `#FAF8FF` ice-tinted canvas using soft ambient shadows (`shadow-md`, `shadow-lg`) paired with subtle `outline-variant` borders and vibrant color-tinted icon badges. Interactive cards and buttons provide tactile lift on hover.

## Shapes

Modern `12px` (`DEFAULT`) and `16px` (`lg`) rounded geometry across cards, panels, and buttons gives the portal a friendly, contemporary pop-up feel, while inputs use `8px` (`sm`) and status pills use `full` (`9999px`).

```yaml
rounded:
  none: 0px
  sm: 8px
  DEFAULT: 12px
  md: 12px
  lg: 16px
  xl: 20px
  full: 9999px
```

## Motion & Micro-interaction

Motion is crisp, mechanical, and restrained. Interactive controls respond within `100ms` with color and border transitions; panel switches settle in `180ms` using a sharp deceleration curve. Zero decorative loops or layout-shifting animations.

```yaml
motion:
  state-change:
    duration: 100ms
    delay: 0ms
    timingFunction: ease-out
  surface-enter:
    duration: 180ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  surface-exit:
    duration: 120ms
    delay: 0ms
    timingFunction: cubic-bezier(0.3, 0, 1, 1)
```

## Voice & Content Strategy

- **Tone of voice:** Formal, clear, and helpful Indonesian academic administration (*resmi, lugas, membantu*). Avoid slang or marketing buzzwords.
- **Capitalisation:** Sentence case for body copy, alerts, and helper text; Title Case for navigation items, page headings, and primary action buttons (e.g., *Masuk dengan NIP*, *Simpan Pemetaan*, *Ekspor Data SNBP*).
- **Terminology:** Use *Program Studi* (Prodi), *Mata Pelajaran Pendukung* (Mapel), *Kurikulum Merdeka / K13*, *NIP*, and *BAK UNTAN* consistently.
- **Numbers & codes:** Always render NIP, Kode Prodi, and Kode Mapel in `mono-md` / `mono-sm` with `tabular-nums`.

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **Input Field** → `@components/input-field.html` — `input-field-text`, `input-field-icon`
- **Table** → `@components/table.html` — `table-standard`, `table-interactive`, `table-selectable`
- **Tabs** → `@components/tabs.html` — `tabs-horizontal`, `tabs-with-icon`
