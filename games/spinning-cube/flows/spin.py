def flow(gc):
    gc.see('Turn the cube with the stick'); gc.wait_seconds(1); gc.shot('cube'); gc.push_stick(1, 0, 20); gc.shot('turned'); gc.push_stick(0, 1, 15); gc.shot('tilted')
