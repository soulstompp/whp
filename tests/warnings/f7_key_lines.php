<?php
// An element written across lines is read on the line its key leaves PHP's compiler, a
// property on its name's, and the variable either is read from there too.
$a = [5, [6]]; $s = "ab"; $o = new stdClass;
$r = $u
[
0
];
$r = $a
[
1
]
[
9
];
$r = $a
[
$k
];
$r = isset($a
[
$k2
]);
$r = $s
[
9
];
unset($a
[
$k3
]);
$r = $a[
'z'
] ?? $u2;
$r = $o
->
q;
$r = $o
->
{
'w'
};
$r = $u3
->
q;
$r = $a[
"k$s"
];
$r = $a[
-
1
];
$r = $a[
1
+
1
];
foreach ($a
[
7
] as $z) {}
echo $a
[
'e'
];
$t = [[1]];
$r = $t
[
0
]
[
$k4
];
// A write is made on the line of the place's last key or property, which reads a variable
// assigned there too.
$f = false;
$f
['a'] =
1;
$b = [];
$b[
$k5
] =
1;
$p = new stdClass;
$p->q
=
$u4;
$i = 1;
try { $i
[
0
]
=
[
]; } catch (Error $e) { echo $e->getLine(), "\n"; }
$n = null;
try { $n
->
q = 1; } catch (Error $e) { echo $e->getLine(), "\n"; }
$c = [];
$c[] =
$u5;
echo "end\n";
