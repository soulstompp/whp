<?php
function r(): string { return NAN; } // refused here
echo "a\n";
var_dump(r());
echo "b\n";
