export def test [] {
  cargo test
}

export def outdated [] {
  cargo outdated --workspace
}

export def run [] {
  # start postgres container if not already running
  if (docker ps --filter "name=sumptureg-pg" --format "{{.Names}}" | str trim | is-empty) {
    print "Starting sumptureg-pg postgres container..."
    docker run -d --name sumptureg-pg -e POSTGRES_PASSWORD=postgres -p 5432:5432 postgres:16
    sleep 2sec
  }

  print "Building frontend..."
  do { cd crates/sumptureg-app; trunk build }

  print "Building server..."
  cargo build -p sumptureg-server

  let target_dir = (cargo metadata --no-deps --format-version 1 | from json | get target_directory)

  if not ("config.local.toml" | path exists) {
    error make { msg: "config.local.toml not found — copy and adapt the example from the repo root" }
  }

  print "Serving at http://127.0.0.1:3000"
  with-env { SUMPTUREG_CONFIG: "config.local.toml" } {
    run-external $"($target_dir)/debug/sumptureg-server"
  }
}
