<?php declare(strict_types=1);
class T { function __toString(): string { return "Ab"; } }
var_dump(join(",", [new T, 1])); // refused here
echo "end\n";
