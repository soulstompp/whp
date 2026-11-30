<?php
// `--` on a key not set warns twice: the second is a later step's.
$a = [];
$a['k']--; // refused here
