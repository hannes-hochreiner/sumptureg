export def test [] {
  cargo test
}

export def outdated [] {
  cargo outdated --workspace
}
