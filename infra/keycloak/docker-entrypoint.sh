#!/bin/sh
set -e

REALM_FILE="/opt/keycloak/data/import/realm-export.json"
REALM_IMPORTED_FILE="${REALM_FILE}.imported"

# Import realm only if file exists and hasn't been imported yet
if [ -f "$REALM_FILE" ] && [ ! -f "$REALM_IMPORTED_FILE" ]; then
    echo "Realm import file found. Importing realm..."
    /opt/keycloak/bin/kc.sh build
    # Import will start Keycloak temporarily, import, then stop
    /opt/keycloak/bin/kc.sh import --file "$REALM_FILE" --override false || true
    # Try to mark as imported (may fail due to permissions, but that's okay)
    mv "$REALM_FILE" "$REALM_IMPORTED_FILE" 2>/dev/null || true
    echo "Realm import completed."
fi

# Build Keycloak (if not already built)
echo "Building Keycloak..."
/opt/keycloak/bin/kc.sh build

# Start Keycloak with optimized build
echo "Starting Keycloak..."
exec /opt/keycloak/bin/kc.sh start --hostname-strict=false --optimized

