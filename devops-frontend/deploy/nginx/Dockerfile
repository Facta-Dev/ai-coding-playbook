# <app> - unprivileged Nginx image carrying the static bundle.
#
# SKETCH (PLAYBOOK_DEVOPS_FRONTEND 4.6, Appendix E): the base image digest
# is a PLACEHOLDER. Pin the digest you test against before you ship; a
# floating tag turns a reproducible release into a moving target.
#
# The image runs as UID 101 (the nginx-unprivileged user) and assumes a
# read-only root filesystem. The server never needs a shell: the healthcheck
# runs wget directly, in exec form.

FROM nginxinc/nginx-unprivileged:1.27-alpine@sha256:0000000000000000000000000000000000000000000000000000000000000000

COPY dist/ /usr/share/nginx/html/
COPY deploy/nginx/nginx.conf /etc/nginx/conf.d/default.conf

USER 101

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s \
  CMD ["wget", "-q", "-O", "/dev/null", "http://127.0.0.1:8080/"]
