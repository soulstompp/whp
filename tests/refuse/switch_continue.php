<?php
foreach ([1, 2] as $i) { switch ($i) { case 1: continue; } echo $i; } // refused here
