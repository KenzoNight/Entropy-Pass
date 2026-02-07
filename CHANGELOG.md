# Changelog

All notable changes to Entropy-Pass will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-02-07

### Added
- Initial release of Entropy-Pass
- Multi-source entropy collection (crypto random, CPU, memory, timing, load average)
- CSPRNG processor using SHA-256 and HMAC-DRBG
- Password generator with customizable options (length 8-128, character types)
- Ambiguous character exclusion option (0, O, 1, l, I)
- Password strength calculator with entropy calculation
- Crack time estimation (assumes 10 billion guesses/sec)
- Real-time strength meter with color-coded display
- One-click copy to clipboard with visual feedback
- Clipboard auto-clear after 60 seconds
- Password history (last 5 passwords, memory-only)
- Click-to-copy from history
- Dark/light theme toggle with smooth transitions
- Theme persistence using localStorage
- Beautiful gradient UI with Tailwind CSS
- Responsive design
- Windows installer (.msi) and portable executable
- Complete security: no network access, no disk persistence
- 50 passing unit tests for Rust backend

### Security
- All operations performed locally
- No network access (enforced by Tauri CSP)
- Passwords never persisted to disk
- Memory cleanup after generation
- Clipboard auto-clear for security
- Cryptographically secure random generation

### Technical
- Built with Tauri (Rust backend + React frontend)
- TypeScript for type safety
- Tailwind CSS for styling
- Vite for fast builds
- Lightweight executable (~7 MB)

[0.1.0]: https://github.com/yourusername/entropy-pass/releases/tag/v0.1.0
