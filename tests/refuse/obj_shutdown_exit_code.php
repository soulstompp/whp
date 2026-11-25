<?php
class D { function __destruct() { echo "~D\n"; } }
$d = new D;
echo "a\n";
exit(3);
