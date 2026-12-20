# Rockport landing page

Publish the contents of site/ at the web root or a subpath. No build command, backend, remote fonts or installer required. For Cloudflare Pages or Vercel set output directory to site. For GitHub Pages publish site/ as the Pages artifact. Keep both font licenses. Serve MP4 files with byte ranges enabled.

Before release, confirm permission to publish each capture and build. Use an external HTTPS storage URL serving the file with Content-Disposition attachment. Verify the downloaded file with Get-FileHash and compare with the build report. Update site/index.html with the matching hash, size, version, installed footprint and changelog. Set release.url and release.date in site/site.js together. Test a fresh download from the deployed origin. Leave both empty for preview. Never upload the private installer to the web root.

The landing page uses analysis/weather/after screenshots, analysis/weather/career/garage.png and the original sprint and pursuit MP4s remuxed for streaming. PC benchmark source is docs/rockport-engine/M13-STREAMING.md. Publish separate minimum and recommended specs only after testing both configurations. The release date is intentionally unannounced.
