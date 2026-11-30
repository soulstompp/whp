<?php
// No namespace may declare an assert(): PHP stops compiling the page with a fatal error.
namespace N;
echo "before\n";
function assert($x) { return $x; }
echo "after\n";
