<?php
// An offset read on the null an unset global reads warns again, a later step's.
echo $GLOBALS['nope']['k']; // refused here
