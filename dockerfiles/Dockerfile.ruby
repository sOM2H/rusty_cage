FROM ruby:3.4-alpine

RUN apk add --no-cache time bash

WORKDIR /workspace
CMD ["bash"] 