import { WorkerEntrypoint } from "cloudflare:workers";

export class Target extends WorkerEntrypoint {
  fetch() {
    return Response.redirect("https://example.invalid/elsewhere", 302);
  }
}

// A proxy that forwards the incoming request as is.
export default class extends WorkerEntrypoint {
  async fetch(request) {
    const response = await this.env.TARGET.fetch(request);
    return new Response(`${request.redirect} ${response.status}`);
  }
}
