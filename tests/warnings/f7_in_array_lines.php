<?php
// in_array() given an array of constants and a constant or no `strict` is an instruction of
// PHP's own that reads its variable as a call does, on the variable's line, where the array is
// empty, or with `strict` every value is an int or a string, or without it every value is a
// string not numeric; else a call that reads it on the call's line. Its constant `strict` it
// reads as a bool with nothing said.
const K = 1;
var_dump(in_array(
  $u1,
  [1, 2]
));
var_dump(in_array(
  $u2,
  ['a', 'b']
));
var_dump(in_array(
  $u3,
  []
));
var_dump(in_array(
  $u4,
  [1, 2],
  true
));
var_dump(in_array(
  $u5,
  ['a', 1],
  true
));
var_dump(in_array(
  $u6,
  [1.5, 2.5],
  true
));
var_dump(in_array(
  $u7,
  ['1', '2']
));
var_dump(in_array(
  $u8,
  ['1a', 'b']
));
var_dump(in_array(
  $u9,
  [' 1', 'b']
));
var_dump(in_array(
  $u10,
  [true, false],
  true
));
var_dump(in_array(
  $u11,
  ['a', 'b'],
  $t
));
var_dump(in_array(
  $u12,
  [1, 2],
  1
));
var_dump(in_array(
  $u13,
  ['a'],
  null
));
var_dump(in_array(
  $u14,
  [-1, 2],
  true
));
var_dump(in_array(
  $u15,
  [PHP_INT_MAX],
  true
));
var_dump(in_array(
  $u16,
  [K],
  true
));
var_dump(in_array(
  $u17,
  ['x' => 'a', 'y' => 'b']
));
echo "end\n";
