# Generate a new day
generate *FLAGS:
    @cargo run --quiet -- generate {{FLAGS}}

# Run a day
run *FLAGS:
    @cargo run --quiet --release -- run {{FLAGS}}

# Fetch the input for a day
fetch *FLAGS:
    @cargo run --quiet -- fetch {{FLAGS}}

# Run tests
test ALL="":
    @bash test.sh {{ALL}}

# Check project for issues
check:
    @cargo fmt --check && cargo clippy

