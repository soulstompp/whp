<?php
// An included page's call_user_func() across lines naming a function another page declared:
// PHP calls it on the call's own line where it knew the function as it compiled the included
// page, which hangs on the order the pages ran in.
// refused at line 3
function early() { throw new Exception("e"); }
include 'inc/f8_user_call_elsewhere.php';
