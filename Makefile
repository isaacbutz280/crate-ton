.PHONY: all build native run clean

# Default behavior: build the docker image for the web app
all: build

# Build the Docker image for the web app
build:
	@echo "Building Docker image for web app..."
	docker build -t crate-ton-webapp .

# Build the native application (release mode)
native:
	@echo "Building native application..."
	cargo build --release

# Run the web app in a Docker container
run: build
	@echo "Running web app in Docker container on http://localhost:8080"
	docker run --rm -p 8080:80 crate-ton-webapp

# Clean up build artifacts
clean:
	@echo "Cleaning up build artifacts..."
	cargo clean
	rm -rf ./web_assets/pkg
