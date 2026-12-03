"use client";

import type { NetworkEvent } from "@/lib/types";

type NodePoint = {
  id: string;
  x: number;
  y: number;
  role: "source" | "destination" | "both";
};

type Edge = {
  id: string;
  from: NodePoint;
  to: NodePoint;
  denied: boolean;
};

export default function NetworkTopology({ events }: { events: NetworkEvent[] }) {
  const nodes = new Map<
    string,
    { source: boolean; destination: boolean; count: number }
  >();

  for (const event of events) {
    const source = nodes.get(event.src_ip) ?? {
      source: false,
      destination: false,
      count: 0
    };
    source.source = true;
    source.count += 1;
    nodes.set(event.src_ip, source);

    const destination = nodes.get(event.dst_ip) ?? {
      source: false,
      destination: false,
      count: 0
    };
    destination.destination = true;
    destination.count += 1;
    nodes.set(event.dst_ip, destination);
  }

  const entries = [...nodes.entries()].slice(0, 24);
  const points: NodePoint[] = entries.map(([id, meta], index) => {
    const angle =
      (index / Math.max(entries.length, 1)) * Math.PI * 2 - Math.PI / 2;

    return {
      id,
      x: 400 + Math.cos(angle) * 285,
      y: 190 + Math.sin(angle) * 135,
      role:
        meta.source && meta.destination
          ? "both"
          : meta.source
            ? "source"
            : "destination"
    };
  });

  const positions = new Map(points.map((point) => [point.id, point]));
  const edges: Edge[] = events.slice(0, 100).flatMap((event) => {
    const from = positions.get(event.src_ip);
    const to = positions.get(event.dst_ip);

    if (!from || !to || from.id === to.id) {
      return [];
    }

    return [{
      id: event.id,
      from,
      to,
      denied: event.action === "denied"
    }];
  });

  const sourceLabel = events.some((event) => event.source === "offline_import")
    ? "OFFLINE PCAP METADATA"
    : "SIMULATED TELEMETRY";

  return (
    <div className="topology-wrap">
      <div className="topology-meta">
        <span>{points.length} ASSETS</span>
        <span>{edges.length} CONNECTIONS</span>
        <span>{sourceLabel}</span>
      </div>
      <svg
        className="topology-svg"
        viewBox="0 0 800 380"
        role="img"
        aria-label={\`Network topology generated from \${sourceLabel.toLowerCase()}\`}
      >
        <defs>
          <pattern
            id="topology-grid"
            width="24"
            height="24"
            patternUnits="userSpaceOnUse"
          >
            <path
              d="M 24 0 L 0 0 0 24"
              fill="none"
              stroke="#1b3447"
              strokeWidth=".7"
            />
          </pattern>
        </defs>
        <rect width="800" height="380" fill="url(#topology-grid)" />
        {edges.map((edge) => (
          <line
            key={edge.id}
            x1={edge.from.x}
            y1={edge.from.y}
            x2={edge.to.x}
            y2={edge.to.y}
            stroke={edge.denied ? "#f06b79" : "#4bbfc0"}
            strokeOpacity={edge.denied ? 0.48 : 0.18}
            strokeWidth={edge.denied ? 1.8 : 0.9}
          />
        ))}
        {points.map((point) => (
          <g key={point.id}>
            <circle
              cx={point.x}
              cy={point.y}
              r="13"
              fill={
                point.role === "source"
                  ? "#174c5a"
                  : point.role === "destination"
                    ? "#203f5e"
                    : "#51416d"
              }
              stroke={
                point.role === "source"
                  ? "#54d6cf"
                  : point.role === "destination"
                    ? "#69aef4"
                    : "#c2a4ff"
              }
              strokeWidth="1.5"
            />
            <circle cx={point.x} cy={point.y} r="3.5" fill="#e7f7ff" />
            <text
              x={point.x}
              y={point.y + 27}
              textAnchor="middle"
              fill="#a8c1d2"
              fontSize="9"
              fontFamily="monospace"
            >
              {point.id}
            </text>
          </g>
        ))}
      </svg>
      <div className="topology-legend">
        <span><i className="source-dot" /> Source asset</span>
        <span><i className="destination-dot" /> Destination asset</span>
        <span><i className="denied-dot" /> Denied connection</span>
      </div>
    </div>
  );
}
