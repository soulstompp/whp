<?php
// `${name}` and `${name[key]}` in a string name a variable, and `${expr}` a variable variable;
// PHP deprecates both as it compiles them.
$a = "A"; $arr = ["k" => "K", 0 => "Z", 2 => "T"]; $n = "a"; $i = 2;
echo "1 ${a}\n";
echo "2 ${arr['k']}\n";
echo "3 ${arr[0]}\n";
echo "4 ${arr[$i]}\n";
echo "5 ${$n}\n";
echo "6 ${'a'}\n";
echo "7 ${"a"}\n";
echo <<<EOT
8 ${a} ${arr['k']}
EOT;
echo "\n9 ${undefined}|\n";
echo "10 ${arr["k"]} {$a}${a}\n";
function f() { $v = "in"; return "${v}"; }
echo f(), "\n";
echo "11 ${arr['missing']}|\n";
