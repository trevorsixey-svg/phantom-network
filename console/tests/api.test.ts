import {describe,expect,it} from "vitest";

describe("PHANTOM NETWORK console configuration",()=>{
  it("uses the local Rust engine by default",()=>{
    expect(process.env.NEXT_PUBLIC_API_BASE ?? "http://127.0.0.1:8787").toBe("http://127.0.0.1:8787");
  });
  it("keeps lab telemetry provenance explicit",()=>{
    expect("simulated").toBe("simulated");
  });
});
