<?php
// A built-in PHP compiles as no call written to by reference: PHP rejects the page.
echo "x\n";
$ref
    =&
    strlen(
    "foo");
