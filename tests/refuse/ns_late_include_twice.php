<?php
namespace A;
include __DIR__ . '/inc/late_site.php';
if (true) { function strlen($s) { return "A\\strlen"; } } // refused here
include __DIR__ . '/inc/late_site.php';
