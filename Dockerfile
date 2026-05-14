FROM rust:1.88-slim-bookworm AS rust-builder
WORKDIR /app/native
RUN apt-get update && apt-get install -y pkg-config libssl-dev curl build-essential && rm -rf /var/lib/apt/lists/*
COPY native/Cargo.toml ./
COPY native/build.rs ./
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs && cargo build --release 2>/dev/null || true
COPY native/src ./src
RUN cargo build --release

FROM node:20-slim AS node-builder
WORKDIR /app
RUN apt-get update && apt-get install -y python3 make g++ && rm -rf /var/lib/apt/lists/*
COPY package.json package-lock.json tsconfig.json ./
RUN npm ci
COPY src ./src
RUN npm run build

FROM node:20-slim AS production
WORKDIR /app
RUN apt-get update && apt-get install -y python3 make g++ && rm -rf /var/lib/apt/lists/*
COPY package.json package-lock.json ./
RUN npm ci --omit=dev && npm cache clean --force
COPY --from=node-builder /app/dist ./dist
COPY native ./native
RUN cp /app/native/target/release/libff_signals_native.so ./native/ 2>/dev/null || true
COPY --from=rust-builder /app/native/target/release/libff_signals_native.so ./native/
RUN mkdir -p /data
ENV NODE_ENV=production
ENV PORT=10000
EXPOSE 10000
CMD ["node", "dist/main.js"]