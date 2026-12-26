# The painted looks crash the page (after the great fall)
Reported by Engine through the coordinator, 2026-12-24 16:45Z. `?pretty` and `?look=brushed` crash at load in the browser:
wash.wgsl does not compile there ("textureLod: no matching overloaded function"). It was so before today. The desktop is fine.
- outline.wgsl reads depth in the same way (`textureSampleLevel(depth, sampler, uv, 0i)`) and does compile on the page, so find
  what differs before changing it: print the GLSL the page was given (naga's output) and read the failing line.
- Mend it with the desktop picture unchanged: the same still before and after, compared.
- Then scripts/web-smoke.sh loads one painted look (`?look=brushed`) as a second short load, failing on any console error. Say
  what it adds in seconds. Show that it fails on the old shader and passes on the new.
- Read docs/world/look22/briefs/look22-common.md first. Give me the hash, both page pictures, and what is still wrong.
