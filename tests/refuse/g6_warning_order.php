<?php
// Where variables not set are an element's or a member's operands, PHP warns of them in its order:
// each computed key first, then at each step its variable, then its key that is a variable.
function f()
{
    echo "f\n";
    return 0;
}
echo "A\n";
$a1[$b1];
echo "B\n";
$a2[$b2 + 0];
echo "C\n";
$a3[f()];
echo "D\n";
$a4[$b4][$c4];
echo "E\n";
$a5[$b5] += 1;
echo "F\n";
$a6[$b6 . ''] += 1;
echo "I\n";
var_dump($a9->$b9);
echo "J\n";
var_dump($a10->{$b10 . ''});
echo "K\n";
var_dump(isset($a11[$b11]));
echo "L\n";
$x = $a12[$b12] ?? 1;
echo "M\n";
$s = 'str';
var_dump($s[$b13]);
echo "N\n";
$arr = [];
var_dump($arr[$b14]);
echo "O\n";
$a15[$b15]++;
var_dump($a15);
echo "P\n";
var_dump($a[1]);
var_dump($a[$c]);
var_dump($a + 1);
var_dump($a + $b);
var_dump($a++);
var_dump(++$b);
var_dump($a->$b);
var_dump($a->$b->{$c[1]});
