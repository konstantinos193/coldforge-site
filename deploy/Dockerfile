# Runtime image for coldforge.app. deploy.sh builds `site` as a static musl
# binary off the server and remote.sh builds this image around it there.
FROM gcr.io/distroless/static-debian12:nonroot
COPY --chmod=0555 site /site
USER nonroot
EXPOSE 3000
ENTRYPOINT ["/site"]
