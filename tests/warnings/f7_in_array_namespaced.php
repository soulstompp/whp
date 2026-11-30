<?php
// in_array() by an unqualified name in a namespace PHP cannot tell is its own as it compiles
// the call: a call that reads its variable on the call's line, whatever the array; by its full
// name, an instruction of its own where the array allows.
namespace A;
var_dump(in_array(
  $u1,
  ['a']
));
var_dump(in_array(
  $u2,
  [1]
));
var_dump(\in_array(
  $u3,
  ['a']
));
var_dump(\in_array(
  $u4,
  [1]
));
echo "end\n";
