# use PowerShell instead of sh:
set shell := ["powershell.exe", "-c"]

start_server_and_clients:
  start powershell "'alice' | cargo run --release --bin race_client; exit"
  start powershell "'bob' | cargo run --release --bin race_client; exit"
  # start powershell "'carl' | cargo run --release --bin race_client; exit"
  # start powershell "'david' | cargo run --release --bin race_client; exit"
  # start powershell "'Eric' | cargo run --release --bin race_client; exit"
  # cargo run --release --bin race_server