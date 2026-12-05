FROM debian:stable-slim
RUN useradd --create-home coordinate && mkdir /home/coordinate/data && chown coordinate /home/coordinate/data
COPY coordinate /usr/local/bin/coordinate
USER coordinate
EXPOSE 7420
ENTRYPOINT ["coordinate", "--no-open", "--data", "/home/coordinate/data"]
