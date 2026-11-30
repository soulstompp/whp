html first
<?php
// What PHP says as it compiles the page goes out before the page's first byte, HTML too.
$s = "\777";
echo "x\n";
?>
html last
