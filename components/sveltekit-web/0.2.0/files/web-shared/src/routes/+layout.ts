// The build is a static SPA shell embedded in the Rust binary; there is
// no SvelteKit server at runtime, so SSR is off everywhere.
export const ssr = false;
export const trailingSlash = 'never';
