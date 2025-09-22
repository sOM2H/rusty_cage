FROM php:8.2-cli-alpine

RUN apk add --no-cache bash

WORKDIR /workspace
CMD ["bash"] 