# Security Policy

## Supported versions

Security fixes are made for the [latest release](https://github.com/Bhimesh1/copy-for-ai/releases/latest) only. Please update before reporting a problem.

## Reporting a vulnerability

Please do not share the details of a vulnerability in a public issue.

[Report it privately on GitHub](https://github.com/Bhimesh1/copy-for-ai/security/advisories/new) instead. If that page is not available to you, open an issue that only asks for a private way to contact the maintainer, [@Bhimesh1](https://github.com/Bhimesh1).

Include the version (`copy-for-ai --version`), what happens, and how to reproduce it. Do not attach files that contain private information.

## Security principles

Copy for AI aims to be:

- Local-first by default
- Transparent about external services
- Careful with file paths and metadata
- Careful with clipboard content
- Explicit before enabling any cloud-based processing

## Sensitive data

Files are converted on your computer. Copy for AI does not upload them, and it does not save the converted text to disk.

- The output can include the file name, but not the folder it is in.
- `.env` files are not supported, because they often contain passwords and keys. Other files are not checked for secrets, so review what you paste.
- Copied text stays on the clipboard until something replaces it, and other programs can read it. If clipboard history or sync is turned on in Windows, Windows may also keep or sync a copy.

Any future feature that sends file contents elsewhere must be turned on by the user first.
