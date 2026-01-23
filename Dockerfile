# Stage 1: Builder
FROM rust:latest AS builder

# Install trunk for building the WebAssembly package
RUN cargo install trunk

# Set the working directory
WORKDIR /usr/src/crate-ton

# Copy the Cargo files to cache dependencies
COPY Cargo.toml Cargo.lock ./

# Copy the actual source code
COPY . .

# Copy the index.html template
COPY web_assets/index.html ./index.html

# Install wasm target
RUN rustup target add wasm32-unknown-unknown

# Build the WebAssembly package with trunk
RUN trunk build --release --dist dist

# Stage 2: Runner
# Use a lightweight nginx image to serve the web app
FROM nginx:alpine

# Copy the static web assets from the builder stage to the nginx web root
COPY --from=builder /usr/src/crate-ton/dist/ /usr/share/nginx/html

# Expose port 80 for nginx
EXPOSE 80

# Command to run nginx in the foreground
CMD ["nginx", "-g", "daemon off;"]
