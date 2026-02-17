#!/usr/bin/env python3
import re

# Read the file
with open('src/pet.rs', 'r') as f:
    content = f.read()

# Pattern to match Pet struct instantiations in tests
pattern = r'(\s+)(let (?:mut )?(?:\w+) = )Pet \{\s*happiness: (\d+),\s*health: (\d+),.*?\s*hunger: (\d+),\s*energy: (\d+),\s*cleanliness: (\d+),\s*\};'

def replacement(match):
    indent = match.group(1)
    var_decl = match.group(2)
    happiness = match.group(3)
    health = match.group(4)
    hunger = match.group(5)
    energy = match.group(6)
    cleanliness = match.group(7)

    return f"{indent}{var_decl}create_test_pet({happiness}, {health}, {hunger}, {energy}, {cleanliness});"

# Replace all matches
new_content = re.sub(pattern, replacement, content, flags=re.DOTALL | re.MULTILINE)

# Write back the file
with open('src/pet.rs', 'w') as f:
    f.write(new_content)

print("Fixed Pet struct instantiations")