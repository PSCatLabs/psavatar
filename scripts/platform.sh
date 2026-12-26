# Sourced from the checkout root by the live app scripts.
platform=$(uname -s)-$(uname -m)
case $platform in
  Darwin-arm64) app=target/PSAvatar.app/Contents/MacOS/PSAvatar ;;
  Linux-x86_64) app=target/release/psavatar-linux ;;
  *) echo "The live app supports Apple Silicon and Linux x86_64, not $platform. Movies need only: bash scripts/setup.sh --movie" >&2; exit 1 ;;
esac
