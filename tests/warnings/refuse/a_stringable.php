<?php
// A description that is an object with __toString, which PHP calls.
class Said {
    public function __toString(): string { return "said"; }
}
echo "before\n";
try {
    assert(false, new Said()); // refused here
} catch (AssertionError $e) {
    echo $e->getMessage(), "\n";
}
echo "after\n";
