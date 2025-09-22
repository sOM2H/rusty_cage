FROM eclipse-temurin:21-alpine

RUN apk add --no-cache bash

WORKDIR /workspace
CMD ["bash"]
