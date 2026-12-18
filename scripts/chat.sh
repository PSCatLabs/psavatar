#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
export PSAVATAR_URL=http://127.0.0.1:18825/v1/chat/completions PSAVATAR_MODEL=qwen
unset PSAVATAR_KEY
if [ "${1:-}" = "--test" ]; then
  export PSAVATAR_METRICS=1
  i=0
  for line in "Hello there" "How are you today" "Tell me about the moon" "What color is the sky" "Where do you live" "What is your favorite song" "Can you sing it" "Do you like flowers" "Tell me a secret" "What time is it" "Thank you for the story"; do
    target/flite/bin/flite -voice slt -t "$line?" -o "target/question-$i.wav"
    i=$((i+1))
  done
  exec target/PSAvatar.app/Contents/MacOS/PSAvatar --loopback-test
fi
exec target/PSAvatar.app/Contents/MacOS/PSAvatar
