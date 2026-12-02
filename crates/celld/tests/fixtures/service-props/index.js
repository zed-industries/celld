import { WorkerEntrypoint } from "cloudflare:workers";

export class Named extends WorkerEntrypoint {
  fetch() {
    return Response.json(this.ctx.props);
  }
}

export default class extends WorkerEntrypoint {
  async fetch(request) {
    if (new URL(request.url).pathname === "/props") {
      return Response.json(this.ctx.props);
    }
    const props = {};
    for (const binding of ["DEFAULT_WITH_PROPS", "NAMED_WITH_PROPS", "WITHOUT_PROPS"]) {
      props[binding] = await (await this.env[binding].fetch("http://service/props")).json();
    }
    return Response.json(props);
  }
}
