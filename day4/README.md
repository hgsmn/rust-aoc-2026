## Algorithm

The printer repeats the instruction string forever, so position `i` of the
barcode is printed by character `i mod p` of an instruction of length `p`.
A length `p` works if no two known colors land on the same instruction slot
with different values. `?` matches anything.

```
function IS_COMPATIBLE(barcode, p):
    pattern ← array of p slots, all set to UNKNOWN

    for i from 0 to length(barcode) - 1:
        color ← barcode[i]
        if color = '?':
            continue                      // no constraint on this position

        slot ← i mod p
        if pattern[slot] = UNKNOWN:
            pattern[slot] ← color         // first known color fixes the slot
        else if pattern[slot] ≠ color:
            return false                  // two different colors in one slot

    return true                           // remaining UNKNOWN slots can be anything


function MIN_INSTRUCTION_LENGTH(barcode):
    for p from 1 to length(barcode):
        if IS_COMPATIBLE(barcode, p):
            return p                      // first match is the smallest
    // unreachable: p = length(barcode) is always compatible


// Part 1: each line is a separate barcode
total ← 0
for each non-empty line in input:
    total ← total + MIN_INSTRUCTION_LENGTH(trim(line))
print total

// Part 2: the whole file is a single barcode
barcode ← concatenation of all trimmed lines
print MIN_INSTRUCTION_LENGTH(barcode)
```

**Complexity:** `IS_COMPATIBLE` is O(n) time and O(p) memory.
`MIN_INSTRUCTION_LENGTH` is O(n²) in the worst case, but most lengths that
don't work are rejected after only a few characters.