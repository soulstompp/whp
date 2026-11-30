<?php
class T { function __toString(): string { return "Ab"; } }
var_dump(str_replace([new T], "x", "AbAb")); // refused here
echo "end\n";
