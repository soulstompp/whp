<?php
// An assertion unpacked, after which PHP cannot compile the description it adds.
echo "before\n";
assert(...[false]); // refused here
echo "after\n";
