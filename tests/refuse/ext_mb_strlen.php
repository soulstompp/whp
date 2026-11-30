<?php
// A function of an extension whp lacks is refused by its name and its extension's.
echo "before\n";
echo mb_strlen("caf\u{e9}"), "\n"; // refused here
