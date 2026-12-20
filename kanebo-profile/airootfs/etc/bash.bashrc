
if [ -x /usr/local/bin/kanebo-fetch ] && [ -z "${_KANEBO_FETCH_SHOWN:-}" ]; then
  _KANEBO_FETCH_SHOWN=1
  /usr/local/bin/kanebo-fetch
fi
