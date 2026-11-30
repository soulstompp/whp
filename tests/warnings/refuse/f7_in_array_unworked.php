<?php
// in_array() given a variable not set on a line of its own beside an array of a constant
// expression whp does not work out as PHP does while compiling, which decides the line PHP
// warns on: refused at the call's line.
var_dump(in_array($u, [1 + 1], true));
var_dump(in_array( // refused at line 6
  $u,
  [1 + 1],
  true
));
