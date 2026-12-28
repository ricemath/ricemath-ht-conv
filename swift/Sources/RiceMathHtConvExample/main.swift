import RiceMathHtConv

do {
    let fd = try petukhovFrictionFactor(re: 10000.0)
    let nu = try gnielinskiNusselt(re: 10000.0, pr: 0.7, fd: fd.value)
    print("fd = \(fd.value)")
    print("Nu = \(nu.value), range = \(nu.outOfRange)")
    let measured = try colburnNusselt(
        re: Measured(value: 50000.0, stdDev: 500.0),
        pr: Measured(value: 5.0, stdDev: 0.05))
    print("Nu = \(measured.value), std dev = \(measured.stdDev), note = \(measured.note == nil ? "none" : "yes")")
    _ = try colburnNusselt(re: -1.0, pr: 0.7)
} catch let error as HtConvError {
    print("\(error.kind): \(error.field): \(error.reason)")
}
