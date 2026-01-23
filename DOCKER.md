# Docker Instructions

This file provides detailed instructions on how to build and run the Docker container for the Crate-Ton Fertility Tracker.

## Quickstart

**1. Build the Docker image:**
```bash
docker build -f Dockerfile -t crate-ton .
```

**2. Run the Docker container:**
```bash
docker run -d -p 8080:80 crate-ton
```
Open your browser to [http://localhost:8080](http://localhost:8080).

**3. Stop the Docker container:**
First, find the container ID:
```bash
docker ps
```
Then, stop the container:
```bash
docker stop <container_id>
```

---

## Detailed Instructions

## Prerequisites

Before you begin, you need to have Docker installed on your system. You can download and install Docker from the official website: [https://www.docker.com/get-started](https://www.docker.com/get-started)

## Building the Docker Image

To build the Docker image, follow these steps:

1.  Open a terminal or command prompt.
2.  Navigate to the root directory of the project (the directory containing the `Dockerfile`).
3.  Run the following command to build the Docker image:

    ```bash
    docker build -f Dockerfile -t crate-ton .
    ```

    This command tells Docker to build an image from the `Dockerfile` in the current directory and tag it with the name `crate-ton`. The `-f Dockerfile` explicitly specifies the Dockerfile to use, and the `.` at the end of the command specifies the build context (the current directory).
    
    **Note:** The `.` at the end of the command is important. It tells Docker where to find the files for the build. You can copy and paste the command above to ensure it is correct.
    
    The build process may take a few minutes, as it needs to download the base Docker images and compile the Rust code.
## Running the Docker Container

Once the Docker image is built, you can run it as a container. It's recommended to run it in "detached" mode so it runs in the background and doesn't tie up your terminal.

1.  To run the container in detached mode, execute the following command in your terminal:

    ```bash
    docker run -d -p 8080:80 crate-ton
    ```

    This command does the following:
    *   `docker run`: This is the command to run a Docker container.
    *   `-d`: This flag runs the container in "detached" mode, meaning it runs in the background.
    *   `-p 8080:80`: This maps port 8080 on your host machine to port 80 inside the Docker container. The web server inside the container listens on port 80, so this makes the web app accessible on your local machine at port 8080. You can change `8080` to any other available port on your machine.
    *   `crate-ton`: This is the name of the image to run.

2.  After running the command, Docker will print the container ID.

3.  Open your web browser and navigate to the following address:

    [http://localhost:8080](http://localhost:8080)

    You should now see the Crate-Ton Fertility Tracker running in your browser.

## Stopping the Docker Container

To stop a Docker container running in detached mode:

1.  First, find the container ID of your running `crate-ton` container:

    ```bash
    docker ps
    ```

    This will list all running containers. Look for the container with the `crate-ton` image. Note down its `CONTAINER ID`.

2.  Then, stop the container using its ID:

    ```bash
    docker stop <container_id>
    ```

    Replace `<container_id>` with the actual ID of your running container.

If you ran the container without the `-d` flag, you can stop it by pressing `Ctrl+C` in the terminal where it is running.