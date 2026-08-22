# Use the official PostgreSQL image
FROM postgres:latest

# Set environment variables for PostgreSQL
ENV POSTGRES_USER=postgres
ENV POSTGRES_PASSWORD=postgres
ENV POSTGRES_DB=invest_app

# Copy migration files into the container
COPY migrations/ /docker-entrypoint-initdb.d/

# Expose the default PostgreSQL port
EXPOSE 5432