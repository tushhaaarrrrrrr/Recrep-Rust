#!/bin/sh
# Polls ngrok's local API for the current public URL.
# When it changes, rewrites S3_PUBLIC_BASE_URL in .env and restarts the bot container.

ENV_FILE="/env/.env"
NGROK_API="http://ngrok:4040/api/tunnels"
BOT_CONTAINER="${BOT_CONTAINER:-recreprust-bot-1}"
POLL_INTERVAL=15
CURRENT_URL=""

echo "[ngrok-watcher] starting — polling every ${POLL_INTERVAL}s"
echo "[ngrok-watcher] bot container: $BOT_CONTAINER"

while true; do
    sleep "$POLL_INTERVAL"

    RESPONSE=$(wget -qO- "$NGROK_API" 2>/dev/null)
    if [ -z "$RESPONSE" ]; then
        echo "[ngrok-watcher] ngrok not ready yet, retrying..."
        continue
    fi

    # Extract first https tunnel URL
    NEW_URL=$(echo "$RESPONSE" \
        | grep -o '"public_url":"https://[^"]*"' \
        | head -1 \
        | cut -d'"' -f4)

    if [ -z "$NEW_URL" ]; then
        echo "[ngrok-watcher] no https tunnel found, retrying..."
        continue
    fi

    # Append /uploads to match expected format
    NEW_URL="${NEW_URL}/uploads"

    # No change — nothing to do
    if [ "$NEW_URL" = "$CURRENT_URL" ]; then
        continue
    fi

    echo "[ngrok-watcher] new URL detected: $NEW_URL"
    CURRENT_URL="$NEW_URL"

    # Update .env
    if grep -q "^S3_PUBLIC_BASE_URL=" "$ENV_FILE"; then
        sed -i "s|^S3_PUBLIC_BASE_URL=.*|S3_PUBLIC_BASE_URL=${NEW_URL}|" "$ENV_FILE"
    else
        echo "S3_PUBLIC_BASE_URL=${NEW_URL}" >> "$ENV_FILE"
    fi
    echo "[ngrok-watcher] .env updated"

    # Restart bot so it picks up the new URL
    echo "[ngrok-watcher] restarting $BOT_CONTAINER..."
    docker restart "$BOT_CONTAINER" && \
        echo "[ngrok-watcher] restart signal sent" || \
        echo "[ngrok-watcher] WARNING: docker restart failed"
done
