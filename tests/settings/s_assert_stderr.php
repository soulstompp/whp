<?php
// With display_errors at stderr, the deprecations of startup and the warnings of a failed
// assertion go to stderr.
echo "page\n";
var_dump(assert(false, "on stderr"));
echo "end\n";
