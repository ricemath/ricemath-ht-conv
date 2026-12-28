// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
@file:Suppress("unused")

package com.ricemath.htconv.kotlin

import com.ricemath.htconv.HtConv

/**
 * rohsenow heat flux.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param csf csf
 * @param n n
 * @param deltaT delta_t
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun rohsenowHeatFlux(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, csf: Double, n: Double, deltaT: Double): Estimate =
    HtConv.rohsenowHeatFlux(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, deltaT).let { Estimate(it.value(), it.outOfRange()) }

/**
 * rohsenow heat flux.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param csf csf
 * @param n n
 * @param deltaT delta_t
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun rohsenowHeatFlux(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, csf: Float, n: Float, deltaT: Float): EstimateF32 =
    HtConv.rohsenowHeatFlux(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, deltaT).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * rohsenow excess temperature.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param csf csf
 * @param n n
 * @param heatFlux heat_flux
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun rohsenowExcessTemperature(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, csf: Double, n: Double, heatFlux: Double): Estimate =
    HtConv.rohsenowExcessTemperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heatFlux).let { Estimate(it.value(), it.outOfRange()) }

/**
 * rohsenow excess temperature.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param csf csf
 * @param n n
 * @param heatFlux heat_flux
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun rohsenowExcessTemperature(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, csf: Float, n: Float, heatFlux: Float): EstimateF32 =
    HtConv.rohsenowExcessTemperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heatFlux).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * zuber critical heat flux.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param constant constant
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun zuberCriticalHeatFlux(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, constant: Double): Estimate =
    HtConv.zuberCriticalHeatFlux(rl, rv, ml, kl, cpl, hfg, st, g, constant).let { Estimate(it.value(), it.outOfRange()) }

/**
 * zuber critical heat flux.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param constant constant
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun zuberCriticalHeatFlux(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, constant: Float): EstimateF32 =
    HtConv.zuberCriticalHeatFlux(rl, rv, ml, kl, cpl, hfg, st, g, constant).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * nusselt film thickness.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param x x
 * @param deltaT delta_t
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun nusseltFilmThickness(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, x: Double, deltaT: Double): Estimate =
    HtConv.nusseltFilmThickness(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT).let { Estimate(it.value(), it.outOfRange()) }

/**
 * nusselt film thickness.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param x x
 * @param deltaT delta_t
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun nusseltFilmThickness(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, x: Float, deltaT: Float): EstimateF32 =
    HtConv.nusseltFilmThickness(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * nusselt film local coefficient.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param x x
 * @param deltaT delta_t
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun nusseltFilmLocalCoefficient(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, x: Double, deltaT: Double): Estimate =
    HtConv.nusseltFilmLocalCoefficient(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT).let { Estimate(it.value(), it.outOfRange()) }

/**
 * nusselt film local coefficient.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param x x
 * @param deltaT delta_t
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun nusseltFilmLocalCoefficient(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, x: Float, deltaT: Float): EstimateF32 =
    HtConv.nusseltFilmLocalCoefficient(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * nusselt film condensation plate.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param length length
 * @param deltaT delta_t
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun nusseltFilmCondensationPlate(rl: Double, rv: Double, ml: Double, kl: Double, cpl: Double, hfg: Double, st: Double, g: Double, length: Double, deltaT: Double): Estimate =
    HtConv.nusseltFilmCondensationPlate(rl, rv, ml, kl, cpl, hfg, st, g, length, deltaT).let { Estimate(it.value(), it.outOfRange()) }

/**
 * nusselt film condensation plate.
 * @param rl rl
 * @param rv rv
 * @param ml ml
 * @param kl kl
 * @param cpl cpl
 * @param hfg hfg
 * @param st st
 * @param g g
 * @param length length
 * @param deltaT delta_t
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun nusseltFilmCondensationPlate(rl: Float, rv: Float, ml: Float, kl: Float, cpl: Float, hfg: Float, st: Float, g: Float, length: Float, deltaT: Float): EstimateF32 =
    HtConv.nusseltFilmCondensationPlate(rl, rv, ml, kl, cpl, hfg, st, g, length, deltaT).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * condensate flow per width.
 * @param meanCoefficient mean_coefficient
 * @param deltaT delta_t
 * @param length length
 * @param latentHeat latent_heat
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun condensateFlowPerWidth(meanCoefficient: Double, deltaT: Double, length: Double, latentHeat: Double): Estimate =
    HtConv.condensateFlowPerWidth(meanCoefficient, deltaT, length, latentHeat).let { Estimate(it.value(), it.outOfRange()) }

/**
 * condensate flow per width.
 * @param meanCoefficient mean_coefficient
 * @param deltaT delta_t
 * @param length length
 * @param latentHeat latent_heat
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun condensateFlowPerWidth(meanCoefficient: Float, deltaT: Float, length: Float, latentHeat: Float): EstimateF32 =
    HtConv.condensateFlowPerWidth(meanCoefficient, deltaT, length, latentHeat).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * film reynolds number.
 * @param flow flow
 * @param liquidViscosity liquid_viscosity
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun filmReynoldsNumber(flow: Double, liquidViscosity: Double): Estimate =
    HtConv.filmReynoldsNumber(flow, liquidViscosity).let { Estimate(it.value(), it.outOfRange()) }

/**
 * film reynolds number.
 * @param flow flow
 * @param liquidViscosity liquid_viscosity
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun filmReynoldsNumber(flow: Float, liquidViscosity: Float): EstimateF32 =
    HtConv.filmReynoldsNumber(flow, liquidViscosity).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * inclined plate gravity.
 * @param g g
 * @param angle angle
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun inclinedPlateGravity(g: Double, angle: Double): Estimate =
    HtConv.inclinedPlateGravity(g, angle).let { Estimate(it.value(), it.outOfRange()) }

/**
 * inclined plate gravity.
 * @param g g
 * @param angle angle
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun inclinedPlateGravity(g: Float, angle: Float): EstimateF32 =
    HtConv.inclinedPlateGravity(g, angle).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The Zuber constant of a large flat plate.
 * @return the constant, about 0.131
 * @throws HtConvException when the C library rejects the call
 */
fun zuberLargePlateConstant(): Double =
    HtConv.zuberLargePlateConstant()

/**
 * The Zuber constant of a large flat plate, single precision.
 * @return the constant, about 0.131
 * @throws HtConvException when the C library rejects the call
 */
fun zuberLargePlateConstantF32(): Float =
    HtConv.zuberLargePlateConstantF32()

/**
 * Calls version of the Java package.
 * @throws HtConvException when the C library rejects the call
 */
fun version(): String =
    HtConv.version()

/**
 * Classifies a C error code. Calculation methods throw instead of returning status codes.
 * @param code C error code
 * @return error kind
 * @throws HtConvException when the C library rejects the call
 */
fun errorKind(code: Int): ErrorKind =
    HtConv.errorKind(code)

/**
 * Calls errorKindName of the Java package.
 * @throws HtConvException when the C library rejects the call
 */
fun errorKindName(code: Int): String =
    HtConv.errorKindName(code)

/**
 * Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).
 * @param re re
 * @param pr pr
 * @param heatFlow heat flow
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun dittusBoelterNusselt(re: Double, pr: Double, heatFlow: Int): Estimate =
    HtConv.dittusBoelterNusselt(re, pr, heatFlow).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).
 * @param re re
 * @param pr pr
 * @param heatFlow heat flow
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun dittusBoelterNusselt(re: Float, pr: Float, heatFlow: Int): EstimateF32 =
    HtConv.dittusBoelterNusselt(re, pr, heatFlow).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Gnielinski Nusselt number for a Darcy friction factor `fd`.
 * @param re re
 * @param pr pr
 * @param fd fd
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun gnielinskiNusselt(re: Double, pr: Double, fd: Double): Estimate =
    HtConv.gnielinskiNusselt(re, pr, fd).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Gnielinski Nusselt number for a Darcy friction factor `fd`.
 * @param re re
 * @param pr pr
 * @param fd fd
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun gnielinskiNusselt(re: Float, pr: Float, fd: Float): EstimateF32 =
    HtConv.gnielinskiNusselt(re, pr, fd).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Petukhov friction factor of smooth tubes.
 * @param re re
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun petukhovFrictionFactor(re: Double): Estimate =
    HtConv.petukhovFrictionFactor(re).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Petukhov friction factor of smooth tubes.
 * @param re re
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun petukhovFrictionFactor(re: Float): EstimateF32 =
    HtConv.petukhovFrictionFactor(re).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Sieder-Tate Nusselt number for turbulent flow.
 * @param re re
 * @param pr pr
 * @param viscosityRatio viscosity ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun siederTateTurbulentNusselt(re: Double, pr: Double, viscosityRatio: Double): Estimate =
    HtConv.siederTateTurbulentNusselt(re, pr, viscosityRatio).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Sieder-Tate Nusselt number for turbulent flow.
 * @param re re
 * @param pr pr
 * @param viscosityRatio viscosity ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun siederTateTurbulentNusselt(re: Float, pr: Float, viscosityRatio: Float): EstimateF32 =
    HtConv.siederTateTurbulentNusselt(re, pr, viscosityRatio).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Colburn Nusselt number.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun colburnNusselt(re: Double, pr: Double): Estimate =
    HtConv.colburnNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Colburn Nusselt number.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun colburnNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.colburnNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Petukhov Nusselt number for a Darcy friction factor `fd`.
 * @param re re
 * @param pr pr
 * @param fd fd
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun petukhovNusselt(re: Double, pr: Double, fd: Double): Estimate =
    HtConv.petukhovNusselt(re, pr, fd).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Petukhov Nusselt number for a Darcy friction factor `fd`.
 * @param re re
 * @param pr pr
 * @param fd fd
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun petukhovNusselt(re: Float, pr: Float, fd: Float): EstimateF32 =
    HtConv.petukhovNusselt(re, pr, fd).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Hausen Nusselt number for laminar thermal entry flow.
 * @param re re
 * @param pr pr
 * @param dOverL d over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun hausenNusselt(re: Double, pr: Double, dOverL: Double): Estimate =
    HtConv.hausenNusselt(re, pr, dOverL).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Hausen Nusselt number for laminar thermal entry flow.
 * @param re re
 * @param pr pr
 * @param dOverL d over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun hausenNusselt(re: Float, pr: Float, dOverL: Float): EstimateF32 =
    HtConv.hausenNusselt(re, pr, dOverL).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Sieder-Tate Nusselt number for laminar thermal entry flow.
 * @param re re
 * @param pr pr
 * @param dOverL d over l
 * @param viscosityRatio viscosity ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun siederTateLaminarNusselt(re: Double, pr: Double, dOverL: Double, viscosityRatio: Double): Estimate =
    HtConv.siederTateLaminarNusselt(re, pr, dOverL, viscosityRatio).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Sieder-Tate Nusselt number for laminar thermal entry flow.
 * @param re re
 * @param pr pr
 * @param dOverL d over l
 * @param viscosityRatio viscosity ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun siederTateLaminarNusselt(re: Float, pr: Float, dOverL: Float, viscosityRatio: Float): EstimateF32 =
    HtConv.siederTateLaminarNusselt(re, pr, dOverL, viscosityRatio).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarLocalNusselt(re: Double, pr: Double): Estimate =
    HtConv.flatPlateLaminarLocalNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarLocalNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.flatPlateLaminarLocalNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarAverageNusselt(re: Double, pr: Double): Estimate =
    HtConv.flatPlateLaminarAverageNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarAverageNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.flatPlateLaminarAverageNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateTurbulentLocalNusselt(re: Double, pr: Double): Estimate =
    HtConv.flatPlateTurbulentLocalNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateTurbulentLocalNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.flatPlateTurbulentLocalNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`
 * @param re re
 * @param pr pr
 * @param reC re c
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateMixedAverageNusselt(re: Double, pr: Double, reC: Double): Estimate =
    HtConv.flatPlateMixedAverageNusselt(re, pr, reC).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`
 * @param re re
 * @param pr pr
 * @param reC re c
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateMixedAverageNusselt(re: Float, pr: Float, reC: Float): EstimateF32 =
    HtConv.flatPlateMixedAverageNusselt(re, pr, reC).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The Churchill-Ozoe laminar local Nusselt number
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillOzoeFlatPlateLocalNusselt(re: Double, pr: Double): Estimate =
    HtConv.churchillOzoeFlatPlateLocalNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The Churchill-Ozoe laminar local Nusselt number
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillOzoeFlatPlateLocalNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.churchillOzoeFlatPlateLocalNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Churchill-Bernstein cylinder Nusselt number
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillBernsteinCylinderNusselt(re: Double, pr: Double): Estimate =
    HtConv.churchillBernsteinCylinderNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Churchill-Bernstein cylinder Nusselt number
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillBernsteinCylinderNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.churchillBernsteinCylinderNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Zukauskas cylinder Nusselt number, `C Re^m Pr^n (Pr/Pr_wall)^(1/4)`.
 * @param re re
 * @param pr pr
 * @param prWall pr wall
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasCylinderNusselt(re: Double, pr: Double, prWall: Double): Estimate =
    HtConv.zukauskasCylinderNusselt(re, pr, prWall).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Zukauskas cylinder Nusselt number, `C Re^m Pr^n (Pr/Pr_wall)^(1/4)`.
 * @param re re
 * @param pr pr
 * @param prWall pr wall
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasCylinderNusselt(re: Float, pr: Float, prWall: Float): EstimateF32 =
    HtConv.zukauskasCylinderNusselt(re, pr, prWall).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Whitaker sphere Nusselt number
 * @param re re
 * @param pr pr
 * @param viscosityRatio viscosity ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun whitakerSphereNusselt(re: Double, pr: Double, viscosityRatio: Double): Estimate =
    HtConv.whitakerSphereNusselt(re, pr, viscosityRatio).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Whitaker sphere Nusselt number
 * @param re re
 * @param pr pr
 * @param viscosityRatio viscosity ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun whitakerSphereNusselt(re: Float, pr: Float, viscosityRatio: Float): EstimateF32 =
    HtConv.whitakerSphereNusselt(re, pr, viscosityRatio).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of natural convection on an isothermal vertical plate
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuVerticalPlateNusselt(ra: Double, pr: Double): Estimate =
    HtConv.churchillChuVerticalPlateNusselt(ra, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of natural convection on an isothermal vertical plate
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuVerticalPlateNusselt(ra: Float, pr: Float): EstimateF32 =
    HtConv.churchillChuVerticalPlateNusselt(ra, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of laminar natural convection on an isothermal vertical plate
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuVerticalPlateLaminarNusselt(ra: Double, pr: Double): Estimate =
    HtConv.churchillChuVerticalPlateLaminarNusselt(ra, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of laminar natural convection on an isothermal vertical plate
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuVerticalPlateLaminarNusselt(ra: Float, pr: Float): EstimateF32 =
    HtConv.churchillChuVerticalPlateLaminarNusselt(ra, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of natural convection on an isothermal horizontal cylinder
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuHorizontalCylinderNusselt(ra: Double, pr: Double): Estimate =
    HtConv.churchillChuHorizontalCylinderNusselt(ra, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of natural convection on an isothermal horizontal cylinder
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuHorizontalCylinderNusselt(ra: Float, pr: Float): EstimateF32 =
    HtConv.churchillChuHorizontalCylinderNusselt(ra, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of natural convection on an isothermal sphere
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillSphereNaturalNusselt(ra: Double, pr: Double): Estimate =
    HtConv.churchillSphereNaturalNusselt(ra, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of natural convection on an isothermal sphere
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillSphereNaturalNusselt(ra: Float, pr: Float): EstimateF32 =
    HtConv.churchillSphereNaturalNusselt(ra, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number for a hot horizontal surface facing up (or a cold surface down).
 * @param ra ra
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun horizontalPlateUpperHotNusselt(ra: Double): Estimate =
    HtConv.horizontalPlateUpperHotNusselt(ra).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number for a hot horizontal surface facing up (or a cold surface down).
 * @param ra ra
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun horizontalPlateUpperHotNusselt(ra: Float): EstimateF32 =
    HtConv.horizontalPlateUpperHotNusselt(ra).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number for a hot horizontal surface facing down (or a cold surface up).
 * @param ra ra
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun horizontalPlateLowerHotNusselt(ra: Double): Estimate =
    HtConv.horizontalPlateLowerHotNusselt(ra).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number for a hot horizontal surface facing down (or a cold surface up).
 * @param ra ra
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun horizontalPlateLowerHotNusselt(ra: Float): EstimateF32 =
    HtConv.horizontalPlateLowerHotNusselt(ra).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Hollands' horizontal air-layer Nusselt number
 * @param ra ra
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun hollandsHorizontalEnclosureNusselt(ra: Double): Estimate =
    HtConv.hollandsHorizontalEnclosureNusselt(ra).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Hollands' horizontal air-layer Nusselt number
 * @param ra ra
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun hollandsHorizontalEnclosureNusselt(ra: Float): EstimateF32 =
    HtConv.hollandsHorizontalEnclosureNusselt(ra).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun globeDropkinHorizontalEnclosureNusselt(ra: Double, pr: Double): Estimate =
    HtConv.globeDropkinHorizontalEnclosureNusselt(ra, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun globeDropkinHorizontalEnclosureNusselt(ra: Float, pr: Float): EstimateF32 =
    HtConv.globeDropkinHorizontalEnclosureNusselt(ra, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:
 * @param ra ra
 * @param pr pr
 * @param hOverL h over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun cattonVerticalEnclosureNusselt(ra: Double, pr: Double, hOverL: Double): Estimate =
    HtConv.cattonVerticalEnclosureNusselt(ra, pr, hOverL).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:
 * @param ra ra
 * @param pr pr
 * @param hOverL h over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun cattonVerticalEnclosureNusselt(ra: Float, pr: Float, hOverL: Float): EstimateF32 =
    HtConv.cattonVerticalEnclosureNusselt(ra, pr, hOverL).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
 * @param ra ra
 * @param pr pr
 * @param hOverL h over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun macgregorEmeryVerticalEnclosureNusselt(ra: Double, pr: Double, hOverL: Double): Estimate =
    HtConv.macgregorEmeryVerticalEnclosureNusselt(ra, pr, hOverL).let { Estimate(it.value(), it.outOfRange()) }

/**
 * MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
 * @param ra ra
 * @param pr pr
 * @param hOverL h over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun macgregorEmeryVerticalEnclosureNusselt(ra: Float, pr: Float, hOverL: Float): EstimateF32 =
    HtConv.macgregorEmeryVerticalEnclosureNusselt(ra, pr, hOverL).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The effective conductivity ratio `k_eff / k` between concentric cylinders
 * @param ra ra
 * @param pr pr
 * @param diameterRatio diameter ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun concentricCylindersConductivityRatio(ra: Double, pr: Double, diameterRatio: Double): Estimate =
    HtConv.concentricCylindersConductivityRatio(ra, pr, diameterRatio).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The effective conductivity ratio `k_eff / k` between concentric cylinders
 * @param ra ra
 * @param pr pr
 * @param diameterRatio diameter ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun concentricCylindersConductivityRatio(ra: Float, pr: Float, diameterRatio: Float): EstimateF32 =
    HtConv.concentricCylindersConductivityRatio(ra, pr, diameterRatio).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The effective conductivity ratio `k_eff / k` between concentric spheres
 * @param ra ra
 * @param pr pr
 * @param diameterRatio diameter ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun concentricSpheresConductivityRatio(ra: Double, pr: Double, diameterRatio: Double): Estimate =
    HtConv.concentricSpheresConductivityRatio(ra, pr, diameterRatio).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The effective conductivity ratio `k_eff / k` between concentric spheres
 * @param ra ra
 * @param pr pr
 * @param diameterRatio diameter ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun concentricSpheresConductivityRatio(ra: Float, pr: Float, diameterRatio: Float): EstimateF32 =
    HtConv.concentricSpheresConductivityRatio(ra, pr, diameterRatio).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of a tube bank in cross flow (Zukauskas).
 * @param layout layout
 * @param re re
 * @param pr pr
 * @param prWall pr wall
 * @param stOverSl st over sl
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasTubeBankNusselt(layout: Int, re: Double, pr: Double, prWall: Double, stOverSl: Double): Estimate =
    HtConv.zukauskasTubeBankNusselt(layout, re, pr, prWall, stOverSl).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The mean Nusselt number of a tube bank in cross flow (Zukauskas).
 * @param layout layout
 * @param re re
 * @param pr pr
 * @param prWall pr wall
 * @param stOverSl st over sl
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasTubeBankNusselt(layout: Int, re: Float, pr: Float, prWall: Float, stOverSl: Float): EstimateF32 =
    HtConv.zukauskasTubeBankNusselt(layout, re, pr, prWall, stOverSl).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The Zukauskas correction for a tube bank with fewer than 20 rows; 1 from 20 rows.
 * @param layout layout
 * @param rows rows (C unsigned 32-bit bit pattern)
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasRowCorrection(layout: Int, rows: Int): Estimate =
    HtConv.zukauskasRowCorrection(layout, rows).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The Zukauskas correction for a tube bank with fewer than 20 rows; 1 from 20 rows.
 * @param layout layout
 * @param rows rows (C unsigned 32-bit bit pattern)
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasRowCorrectionF32(layout: Int, rows: Int): EstimateF32 =
    HtConv.zukauskasRowCorrectionF32(layout, rows).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The largest velocity in a tube bank over the approach velocity, `V_max / V`.
 * @param layout layout
 * @param stOverD st over d
 * @param slOverD sl over d
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun tubeBankMaxVelocityRatio(layout: Int, stOverD: Double, slOverD: Double): Estimate =
    HtConv.tubeBankMaxVelocityRatio(layout, stOverD, slOverD).let { Estimate(it.value(), it.outOfRange()) }

/**
 * The largest velocity in a tube bank over the approach velocity, `V_max / V`.
 * @param layout layout
 * @param stOverD st over d
 * @param slOverD sl over d
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun tubeBankMaxVelocityRatio(layout: Int, stOverD: Float, slOverD: Float): EstimateF32 =
    HtConv.tubeBankMaxVelocityRatio(layout, stOverD, slOverD).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * fand cylinder nusselt; Re from 0.1 to 1e5.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun fandCylinderNusselt(re: Double, pr: Double): Estimate =
    HtConv.fandCylinderNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * fand cylinder nusselt; Re from 0.1 to 1e5.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun fandCylinderNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.fandCylinderNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * perkins leppert cylinder nusselt; Re from 2e3 to 1.2e5; Pr from 1 to 7.
 * @param re re
 * @param pr pr
 * @param viscosityRatio viscosity ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun perkinsLeppertCylinderNusselt(re: Double, pr: Double, viscosityRatio: Double): Estimate =
    HtConv.perkinsLeppertCylinderNusselt(re, pr, viscosityRatio).let { Estimate(it.value(), it.outOfRange()) }

/**
 * perkins leppert cylinder nusselt; Re from 2e3 to 1.2e5; Pr from 1 to 7.
 * @param re re
 * @param pr pr
 * @param viscosityRatio viscosity ratio
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun perkinsLeppertCylinderNusselt(re: Float, pr: Float, viscosityRatio: Float): EstimateF32 =
    HtConv.perkinsLeppertCylinderNusselt(re, pr, viscosityRatio).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * sanitjai goldstein cylinder nusselt; Re from 2e3 to 9e4; Pr from 0.7 to 176.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun sanitjaiGoldsteinCylinderNusselt(re: Double, pr: Double): Estimate =
    HtConv.sanitjaiGoldsteinCylinderNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * sanitjai goldstein cylinder nusselt; Re from 2e3 to 9e4; Pr from 0.7 to 176.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun sanitjaiGoldsteinCylinderNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.sanitjaiGoldsteinCylinderNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * flat plate laminar heat flux local nusselt; Re below 5e5; Pr at least 0.6.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarHeatFluxLocalNusselt(re: Double, pr: Double): Estimate =
    HtConv.flatPlateLaminarHeatFluxLocalNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * flat plate laminar heat flux local nusselt; Re below 5e5; Pr at least 0.6.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarHeatFluxLocalNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.flatPlateLaminarHeatFluxLocalNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * flat plate turbulent heat flux local nusselt; Re from 5e5 to 1e8; Pr from 0.6 to 60.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateTurbulentHeatFluxLocalNusselt(re: Double, pr: Double): Estimate =
    HtConv.flatPlateTurbulentHeatFluxLocalNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * flat plate turbulent heat flux local nusselt; Re from 5e5 to 1e8; Pr from 0.6 to 60.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateTurbulentHeatFluxLocalNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.flatPlateTurbulentHeatFluxLocalNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * churchill ozoe heat flux local nusselt; Re below 5e5.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillOzoeHeatFluxLocalNusselt(re: Double, pr: Double): Estimate =
    HtConv.churchillOzoeHeatFluxLocalNusselt(re, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * churchill ozoe heat flux local nusselt; Re below 5e5.
 * @param re re
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun churchillOzoeHeatFluxLocalNusselt(re: Float, pr: Float): EstimateF32 =
    HtConv.churchillOzoeHeatFluxLocalNusselt(re, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * unheated start laminar factor; No range flag; returns a multiplier; 0 &lt;= `xi_over_x` &lt; 1.
 * @param xiOverX xi over x
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun unheatedStartLaminarFactor(xiOverX: Double): Estimate =
    HtConv.unheatedStartLaminarFactor(xiOverX).let { Estimate(it.value(), it.outOfRange()) }

/**
 * unheated start laminar factor; No range flag; returns a multiplier; 0 &lt;= `xi_over_x` &lt; 1.
 * @param xiOverX xi over x
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun unheatedStartLaminarFactor(xiOverX: Float): EstimateF32 =
    HtConv.unheatedStartLaminarFactor(xiOverX).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * unheated start turbulent factor; No range flag; returns a multiplier; 0 &lt;= `xi_over_x` &lt; 1.
 * @param xiOverX xi over x
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun unheatedStartTurbulentFactor(xiOverX: Double): Estimate =
    HtConv.unheatedStartTurbulentFactor(xiOverX).let { Estimate(it.value(), it.outOfRange()) }

/**
 * unheated start turbulent factor; No range flag; returns a multiplier; 0 &lt;= `xi_over_x` &lt; 1.
 * @param xiOverX xi over x
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun unheatedStartTurbulentFactor(xiOverX: Float): EstimateF32 =
    HtConv.unheatedStartTurbulentFactor(xiOverX).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * seban shimazaki nusselt; Pe from 100 to 1e4.
 * @param pe pe
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun sebanShimazakiNusselt(pe: Double): Estimate =
    HtConv.sebanShimazakiNusselt(pe).let { Estimate(it.value(), it.outOfRange()) }

/**
 * seban shimazaki nusselt; Pe from 100 to 1e4.
 * @param pe pe
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun sebanShimazakiNusselt(pe: Float): EstimateF32 =
    HtConv.sebanShimazakiNusselt(pe).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * skupinski nusselt; Pe from 100 to 1e4.
 * @param pe pe
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun skupinskiNusselt(pe: Double): Estimate =
    HtConv.skupinskiNusselt(pe).let { Estimate(it.value(), it.outOfRange()) }

/**
 * skupinski nusselt; Pe from 100 to 1e4.
 * @param pe pe
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun skupinskiNusselt(pe: Float): EstimateF32 =
    HtConv.skupinskiNusselt(pe).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * lyon nusselt; Pe from 100 to 1e4.
 * @param pe pe
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun lyonNusselt(pe: Double): Estimate =
    HtConv.lyonNusselt(pe).let { Estimate(it.value(), it.outOfRange()) }

/**
 * lyon nusselt; Pe from 100 to 1e4.
 * @param pe pe
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun lyonNusselt(pe: Float): EstimateF32 =
    HtConv.lyonNusselt(pe).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * VDI laminar mean Nusselt number at constant wall temperature.
 * @param re re
 * @param pr pr
 * @param dOverL d over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun vdiLaminarMeanNusseltT(re: Double, pr: Double, dOverL: Double): Estimate =
    HtConv.vdiLaminarMeanNusseltT(re, pr, dOverL).let { Estimate(it.value(), it.outOfRange()) }

/**
 * VDI laminar mean Nusselt number at constant wall temperature.
 * @param re re
 * @param pr pr
 * @param dOverL d over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun vdiLaminarMeanNusseltT(re: Float, pr: Float, dOverL: Float): EstimateF32 =
    HtConv.vdiLaminarMeanNusseltT(re, pr, dOverL).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Shah entry-length mean Nusselt number at constant wall temperature.
 * @param re re
 * @param pr pr
 * @param dOverL d over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun shahEntryMeanNusseltT(re: Double, pr: Double, dOverL: Double): Estimate =
    HtConv.shahEntryMeanNusseltT(re, pr, dOverL).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Shah entry-length mean Nusselt number at constant wall temperature.
 * @param re re
 * @param pr pr
 * @param dOverL d over l
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun shahEntryMeanNusseltT(re: Float, pr: Float, dOverL: Float): EstimateF32 =
    HtConv.shahEntryMeanNusseltT(re, pr, dOverL).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Shah-London rectangular duct Nusselt number at constant wall temperature.
 * @param aspect aspect
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun shahLondonRectangularNusseltT(aspect: Double): Estimate =
    HtConv.shahLondonRectangularNusseltT(aspect).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Shah-London rectangular duct Nusselt number at constant wall temperature.
 * @param aspect aspect
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun shahLondonRectangularNusseltT(aspect: Float): EstimateF32 =
    HtConv.shahLondonRectangularNusseltT(aspect).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Shah-London rectangular duct Nusselt number at constant heat flux.
 * @param aspect aspect
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun shahLondonRectangularNusseltH1(aspect: Double): Estimate =
    HtConv.shahLondonRectangularNusseltH1(aspect).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Shah-London rectangular duct Nusselt number at constant heat flux.
 * @param aspect aspect
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun shahLondonRectangularNusseltH1(aspect: Float): EstimateF32 =
    HtConv.shahLondonRectangularNusseltH1(aspect).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Hydraulic diameter of a rectangular duct; no range flag.
 * @param width width
 * @param height height
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun rectangularHydraulicDiameter(width: Double, height: Double): Estimate =
    HtConv.rectangularHydraulicDiameter(width, height).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Hydraulic diameter of a rectangular duct; no range flag.
 * @param width width
 * @param height height
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun rectangularHydraulicDiameter(width: Float, height: Float): EstimateF32 =
    HtConv.rectangularHydraulicDiameter(width, height).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Haaland friction factor for a rough tube.
 * @param re re
 * @param relRoughness rel roughness
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun haalandFrictionFactor(re: Double, relRoughness: Double): Estimate =
    HtConv.haalandFrictionFactor(re, relRoughness).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Haaland friction factor for a rough tube.
 * @param re re
 * @param relRoughness rel roughness
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun haalandFrictionFactor(re: Float, relRoughness: Float): EstimateF32 =
    HtConv.haalandFrictionFactor(re, relRoughness).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Swamee-Jain friction factor for a rough tube.
 * @param re re
 * @param relRoughness rel roughness
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun swameeJainFrictionFactor(re: Double, relRoughness: Double): Estimate =
    HtConv.swameeJainFrictionFactor(re, relRoughness).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Swamee-Jain friction factor for a rough tube.
 * @param re re
 * @param relRoughness rel roughness
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun swameeJainFrictionFactor(re: Float, relRoughness: Float): EstimateF32 =
    HtConv.swameeJainFrictionFactor(re, relRoughness).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Colebrook friction factor for a rough tube.
 * @param re re
 * @param relRoughness rel roughness
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun colebrookFrictionFactor(re: Double, relRoughness: Double): Estimate =
    HtConv.colebrookFrictionFactor(re, relRoughness).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Colebrook friction factor for a rough tube.
 * @param re re
 * @param relRoughness rel roughness
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun colebrookFrictionFactor(re: Float, relRoughness: Float): EstimateF32 =
    HtConv.colebrookFrictionFactor(re, relRoughness).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Mixed convection Nusselt number; `assisting` is 0 (opposing) or 1 (assisting).
 * @param nuForced nu forced
 * @param nuNatural nu natural
 * @param exponent exponent
 * @param assisting assisting
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun mixedConvectionNusselt(nuForced: Double, nuNatural: Double, exponent: Double, assisting: Int): Estimate =
    HtConv.mixedConvectionNusselt(nuForced, nuNatural, exponent, assisting).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Mixed convection Nusselt number; `assisting` is 0 (opposing) or 1 (assisting).
 * @param nuForced nu forced
 * @param nuNatural nu natural
 * @param exponent exponent
 * @param assisting assisting
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun mixedConvectionNusselt(nuForced: Float, nuNatural: Float, exponent: Float, assisting: Int): EstimateF32 =
    HtConv.mixedConvectionNusselt(nuForced, nuNatural, exponent, assisting).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Richardson number `Gr / Re^2`.
 * @param gr gr
 * @param re re
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun richardsonNumber(gr: Double, re: Double): Estimate =
    HtConv.richardsonNumber(gr, re).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Richardson number `Gr / Re^2`.
 * @param gr gr
 * @param re re
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun richardsonNumber(gr: Float, re: Float): EstimateF32 =
    HtConv.richardsonNumber(gr, re).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Popiel-Churchill vertical cylinder natural convection Nusselt number.
 * @param ra ra
 * @param pr pr
 * @param lOverD l over d
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun popielChurchillVerticalCylinderNusselt(ra: Double, pr: Double, lOverD: Double): Estimate =
    HtConv.popielChurchillVerticalCylinderNusselt(ra, pr, lOverD).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Popiel-Churchill vertical cylinder natural convection Nusselt number.
 * @param ra ra
 * @param pr pr
 * @param lOverD l over d
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun popielChurchillVerticalCylinderNusselt(ra: Float, pr: Float, lOverD: Float): EstimateF32 =
    HtConv.popielChurchillVerticalCylinderNusselt(ra, pr, lOverD).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * Kuehn-Goldstein horizontal cylinder natural convection Nusselt number.
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun kuehnGoldsteinHorizontalCylinderNusselt(ra: Double, pr: Double): Estimate =
    HtConv.kuehnGoldsteinHorizontalCylinderNusselt(ra, pr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * Kuehn-Goldstein horizontal cylinder natural convection Nusselt number.
 * @param ra ra
 * @param pr pr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun kuehnGoldsteinHorizontalCylinderNusselt(ra: Float, pr: Float): EstimateF32 =
    HtConv.kuehnGoldsteinHorizontalCylinderNusselt(ra, pr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * straight fin efficiency adiabatic tip.
 * @param ml ml
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun straightFinEfficiencyAdiabaticTip(ml: Double): Estimate =
    HtConv.straightFinEfficiencyAdiabaticTip(ml).let { Estimate(it.value(), it.outOfRange()) }

/**
 * straight fin efficiency adiabatic tip.
 * @param ml ml
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun straightFinEfficiencyAdiabaticTip(ml: Float): EstimateF32 =
    HtConv.straightFinEfficiencyAdiabaticTip(ml).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * straight fin efficiency convective tip.
 * @param ml ml
 * @param tipParameter tip parameter
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun straightFinEfficiencyConvectiveTip(ml: Double, tipParameter: Double): Estimate =
    HtConv.straightFinEfficiencyConvectiveTip(ml, tipParameter).let { Estimate(it.value(), it.outOfRange()) }

/**
 * straight fin efficiency convective tip.
 * @param ml ml
 * @param tipParameter tip parameter
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun straightFinEfficiencyConvectiveTip(ml: Float, tipParameter: Float): EstimateF32 =
    HtConv.straightFinEfficiencyConvectiveTip(ml, tipParameter).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * pin fin efficiency adiabatic tip.
 * @param ml ml
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun pinFinEfficiencyAdiabaticTip(ml: Double): Estimate =
    HtConv.pinFinEfficiencyAdiabaticTip(ml).let { Estimate(it.value(), it.outOfRange()) }

/**
 * pin fin efficiency adiabatic tip.
 * @param ml ml
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun pinFinEfficiencyAdiabaticTip(ml: Float): EstimateF32 =
    HtConv.pinFinEfficiencyAdiabaticTip(ml).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * pin fin efficiency convective tip.
 * @param ml ml
 * @param tipParameter tip parameter
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun pinFinEfficiencyConvectiveTip(ml: Double, tipParameter: Double): Estimate =
    HtConv.pinFinEfficiencyConvectiveTip(ml, tipParameter).let { Estimate(it.value(), it.outOfRange()) }

/**
 * pin fin efficiency convective tip.
 * @param ml ml
 * @param tipParameter tip parameter
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun pinFinEfficiencyConvectiveTip(ml: Float, tipParameter: Float): EstimateF32 =
    HtConv.pinFinEfficiencyConvectiveTip(ml, tipParameter).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * corrected fin length.
 * @param length length
 * @param areaOverPerimeter area over perimeter
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun correctedFinLength(length: Double, areaOverPerimeter: Double): Estimate =
    HtConv.correctedFinLength(length, areaOverPerimeter).let { Estimate(it.value(), it.outOfRange()) }

/**
 * corrected fin length.
 * @param length length
 * @param areaOverPerimeter area over perimeter
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun correctedFinLength(length: Float, areaOverPerimeter: Float): EstimateF32 =
    HtConv.correctedFinLength(length, areaOverPerimeter).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * overall surface efficiency.
 * @param finEfficiency fin efficiency
 * @param finArea fin area
 * @param totalArea total area
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun overallSurfaceEfficiency(finEfficiency: Double, finArea: Double, totalArea: Double): Estimate =
    HtConv.overallSurfaceEfficiency(finEfficiency, finArea, totalArea).let { Estimate(it.value(), it.outOfRange()) }

/**
 * overall surface efficiency.
 * @param finEfficiency fin efficiency
 * @param finArea fin area
 * @param totalArea total area
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun overallSurfaceEfficiency(finEfficiency: Float, finArea: Float, totalArea: Float): EstimateF32 =
    HtConv.overallSurfaceEfficiency(finEfficiency, finArea, totalArea).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * annular fin efficiency adiabatic tip.
 * @param innerMr inner mr
 * @param outerMr outer mr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun annularFinEfficiencyAdiabaticTip(innerMr: Double, outerMr: Double): Estimate =
    HtConv.annularFinEfficiencyAdiabaticTip(innerMr, outerMr).let { Estimate(it.value(), it.outOfRange()) }

/**
 * annular fin efficiency adiabatic tip.
 * @param innerMr inner mr
 * @param outerMr outer mr
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun annularFinEfficiencyAdiabaticTip(innerMr: Float, outerMr: Float): EstimateF32 =
    HtConv.annularFinEfficiencyAdiabaticTip(innerMr, outerMr).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * annular fin efficiency convective tip.
 * @param innerMr inner mr
 * @param outerMr outer mr
 * @param tipParameter tip parameter
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun annularFinEfficiencyConvectiveTip(innerMr: Double, outerMr: Double, tipParameter: Double): Estimate =
    HtConv.annularFinEfficiencyConvectiveTip(innerMr, outerMr, tipParameter).let { Estimate(it.value(), it.outOfRange()) }

/**
 * annular fin efficiency convective tip.
 * @param innerMr inner mr
 * @param outerMr outer mr
 * @param tipParameter tip parameter
 * @return computed value and range code
 * @throws HtConvException when the C library rejects the call
 */
fun annularFinEfficiencyConvectiveTip(innerMr: Float, outerMr: Float, tipParameter: Float): EstimateF32 =
    HtConv.annularFinEfficiencyConvectiveTip(innerMr, outerMr, tipParameter).let { EstimateF32(it.value(), it.outOfRange()) }

/**
 * The dittus_boelter_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param heatFlow the fixed choice
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun dittusBoelterNusselt(re: Measured, pr: Measured, heatFlow: Int): UncertainResult =
    HtConv.dittusBoelterNusselt(re, pr, heatFlow).toResult()

/**
 * The dittus_boelter_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @param heatFlow the fixed choice
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun dittusBoelterNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null, heatFlow: Int): UncertainResult =
    HtConv.dittusBoelterNusseltPropagate(value, stdDev, correlation, heatFlow).toResult()

/**
 * The gnielinski_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param fd measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun gnielinskiNusselt(re: Measured, pr: Measured, fd: Measured): UncertainResult =
    HtConv.gnielinskiNusselt(re, pr, fd).toResult()

/**
 * The gnielinski_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun gnielinskiNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.gnielinskiNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The petukhov_friction_factor with measured inputs.
 * @param re measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun petukhovFrictionFactor(re: Measured): UncertainResult =
    HtConv.petukhovFrictionFactor(re).toResult()

/**
 * The petukhov_friction_factor with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun petukhovFrictionFactorPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.petukhovFrictionFactorPropagate(value, stdDev, correlation).toResult()

/**
 * The sieder_tate_turbulent_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param viscosityRatio measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun siederTateTurbulentNusselt(re: Measured, pr: Measured, viscosityRatio: Measured): UncertainResult =
    HtConv.siederTateTurbulentNusselt(re, pr, viscosityRatio).toResult()

/**
 * The sieder_tate_turbulent_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun siederTateTurbulentNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.siederTateTurbulentNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The colburn_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun colburnNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.colburnNusselt(re, pr).toResult()

/**
 * The colburn_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun colburnNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.colburnNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The petukhov_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param fd measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun petukhovNusselt(re: Measured, pr: Measured, fd: Measured): UncertainResult =
    HtConv.petukhovNusselt(re, pr, fd).toResult()

/**
 * The petukhov_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun petukhovNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.petukhovNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The hausen_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param dOverL measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun hausenNusselt(re: Measured, pr: Measured, dOverL: Measured): UncertainResult =
    HtConv.hausenNusselt(re, pr, dOverL).toResult()

/**
 * The hausen_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun hausenNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.hausenNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The sieder_tate_laminar_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param dOverL measured input
 * @param viscosityRatio measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun siederTateLaminarNusselt(re: Measured, pr: Measured, dOverL: Measured, viscosityRatio: Measured): UncertainResult =
    HtConv.siederTateLaminarNusselt(re, pr, dOverL, viscosityRatio).toResult()

/**
 * The sieder_tate_laminar_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun siederTateLaminarNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.siederTateLaminarNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The flat_plate_laminar_local_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarLocalNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.flatPlateLaminarLocalNusselt(re, pr).toResult()

/**
 * The flat_plate_laminar_local_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarLocalNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.flatPlateLaminarLocalNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The flat_plate_laminar_average_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarAverageNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.flatPlateLaminarAverageNusselt(re, pr).toResult()

/**
 * The flat_plate_laminar_average_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarAverageNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.flatPlateLaminarAverageNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The flat_plate_turbulent_local_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateTurbulentLocalNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.flatPlateTurbulentLocalNusselt(re, pr).toResult()

/**
 * The flat_plate_turbulent_local_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateTurbulentLocalNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.flatPlateTurbulentLocalNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The flat_plate_mixed_average_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param reC measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateMixedAverageNusselt(re: Measured, pr: Measured, reC: Measured): UncertainResult =
    HtConv.flatPlateMixedAverageNusselt(re, pr, reC).toResult()

/**
 * The flat_plate_mixed_average_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateMixedAverageNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.flatPlateMixedAverageNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The churchill_ozoe_flat_plate_local_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillOzoeFlatPlateLocalNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.churchillOzoeFlatPlateLocalNusselt(re, pr).toResult()

/**
 * The churchill_ozoe_flat_plate_local_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillOzoeFlatPlateLocalNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.churchillOzoeFlatPlateLocalNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The churchill_bernstein_cylinder_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillBernsteinCylinderNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.churchillBernsteinCylinderNusselt(re, pr).toResult()

/**
 * The churchill_bernstein_cylinder_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillBernsteinCylinderNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.churchillBernsteinCylinderNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The zukauskas_cylinder_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param prWall measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasCylinderNusselt(re: Measured, pr: Measured, prWall: Measured): UncertainResult =
    HtConv.zukauskasCylinderNusselt(re, pr, prWall).toResult()

/**
 * The zukauskas_cylinder_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasCylinderNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.zukauskasCylinderNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The whitaker_sphere_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param viscosityRatio measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun whitakerSphereNusselt(re: Measured, pr: Measured, viscosityRatio: Measured): UncertainResult =
    HtConv.whitakerSphereNusselt(re, pr, viscosityRatio).toResult()

/**
 * The whitaker_sphere_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun whitakerSphereNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.whitakerSphereNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The churchill_chu_vertical_plate_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuVerticalPlateNusselt(ra: Measured, pr: Measured): UncertainResult =
    HtConv.churchillChuVerticalPlateNusselt(ra, pr).toResult()

/**
 * The churchill_chu_vertical_plate_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuVerticalPlateNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.churchillChuVerticalPlateNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The churchill_chu_vertical_plate_laminar_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuVerticalPlateLaminarNusselt(ra: Measured, pr: Measured): UncertainResult =
    HtConv.churchillChuVerticalPlateLaminarNusselt(ra, pr).toResult()

/**
 * The churchill_chu_vertical_plate_laminar_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuVerticalPlateLaminarNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.churchillChuVerticalPlateLaminarNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The churchill_chu_horizontal_cylinder_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuHorizontalCylinderNusselt(ra: Measured, pr: Measured): UncertainResult =
    HtConv.churchillChuHorizontalCylinderNusselt(ra, pr).toResult()

/**
 * The churchill_chu_horizontal_cylinder_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillChuHorizontalCylinderNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.churchillChuHorizontalCylinderNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The churchill_sphere_natural_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillSphereNaturalNusselt(ra: Measured, pr: Measured): UncertainResult =
    HtConv.churchillSphereNaturalNusselt(ra, pr).toResult()

/**
 * The churchill_sphere_natural_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillSphereNaturalNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.churchillSphereNaturalNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The horizontal_plate_upper_hot_nusselt with measured inputs.
 * @param ra measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun horizontalPlateUpperHotNusselt(ra: Measured): UncertainResult =
    HtConv.horizontalPlateUpperHotNusselt(ra).toResult()

/**
 * The horizontal_plate_upper_hot_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun horizontalPlateUpperHotNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.horizontalPlateUpperHotNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The horizontal_plate_lower_hot_nusselt with measured inputs.
 * @param ra measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun horizontalPlateLowerHotNusselt(ra: Measured): UncertainResult =
    HtConv.horizontalPlateLowerHotNusselt(ra).toResult()

/**
 * The horizontal_plate_lower_hot_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun horizontalPlateLowerHotNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.horizontalPlateLowerHotNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The hollands_horizontal_enclosure_nusselt with measured inputs.
 * @param ra measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun hollandsHorizontalEnclosureNusselt(ra: Measured): UncertainResult =
    HtConv.hollandsHorizontalEnclosureNusselt(ra).toResult()

/**
 * The hollands_horizontal_enclosure_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun hollandsHorizontalEnclosureNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.hollandsHorizontalEnclosureNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The globe_dropkin_horizontal_enclosure_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun globeDropkinHorizontalEnclosureNusselt(ra: Measured, pr: Measured): UncertainResult =
    HtConv.globeDropkinHorizontalEnclosureNusselt(ra, pr).toResult()

/**
 * The globe_dropkin_horizontal_enclosure_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun globeDropkinHorizontalEnclosureNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.globeDropkinHorizontalEnclosureNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The catton_vertical_enclosure_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @param hOverL measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun cattonVerticalEnclosureNusselt(ra: Measured, pr: Measured, hOverL: Measured): UncertainResult =
    HtConv.cattonVerticalEnclosureNusselt(ra, pr, hOverL).toResult()

/**
 * The catton_vertical_enclosure_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun cattonVerticalEnclosureNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.cattonVerticalEnclosureNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The macgregor_emery_vertical_enclosure_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @param hOverL measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun macgregorEmeryVerticalEnclosureNusselt(ra: Measured, pr: Measured, hOverL: Measured): UncertainResult =
    HtConv.macgregorEmeryVerticalEnclosureNusselt(ra, pr, hOverL).toResult()

/**
 * The macgregor_emery_vertical_enclosure_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun macgregorEmeryVerticalEnclosureNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.macgregorEmeryVerticalEnclosureNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The concentric_cylinders_conductivity_ratio with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @param diameterRatio measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun concentricCylindersConductivityRatio(ra: Measured, pr: Measured, diameterRatio: Measured): UncertainResult =
    HtConv.concentricCylindersConductivityRatio(ra, pr, diameterRatio).toResult()

/**
 * The concentric_cylinders_conductivity_ratio with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun concentricCylindersConductivityRatioPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.concentricCylindersConductivityRatioPropagate(value, stdDev, correlation).toResult()

/**
 * The concentric_spheres_conductivity_ratio with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @param diameterRatio measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun concentricSpheresConductivityRatio(ra: Measured, pr: Measured, diameterRatio: Measured): UncertainResult =
    HtConv.concentricSpheresConductivityRatio(ra, pr, diameterRatio).toResult()

/**
 * The concentric_spheres_conductivity_ratio with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun concentricSpheresConductivityRatioPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.concentricSpheresConductivityRatioPropagate(value, stdDev, correlation).toResult()

/**
 * The zukauskas_tube_bank_nusselt with measured inputs.
 * @param layout the fixed choice
 * @param re measured input
 * @param pr measured input
 * @param prWall measured input
 * @param stOverSl measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasTubeBankNusselt(layout: Int, re: Measured, pr: Measured, prWall: Measured, stOverSl: Measured): UncertainResult =
    HtConv.zukauskasTubeBankNusselt(layout, re, pr, prWall, stOverSl).toResult()

/**
 * The zukauskas_tube_bank_nusselt with arrays and a correlation matrix.
 * @param layout the fixed choice
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun zukauskasTubeBankNusseltPropagate(layout: Int, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.zukauskasTubeBankNusseltPropagate(layout, value, stdDev, correlation).toResult()

/**
 * The tube_bank_max_velocity_ratio with measured inputs.
 * @param layout the fixed choice
 * @param stOverD measured input
 * @param slOverD measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun tubeBankMaxVelocityRatio(layout: Int, stOverD: Measured, slOverD: Measured): UncertainResult =
    HtConv.tubeBankMaxVelocityRatio(layout, stOverD, slOverD).toResult()

/**
 * The tube_bank_max_velocity_ratio with arrays and a correlation matrix.
 * @param layout the fixed choice
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun tubeBankMaxVelocityRatioPropagate(layout: Int, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.tubeBankMaxVelocityRatioPropagate(layout, value, stdDev, correlation).toResult()

/**
 * The fand_cylinder_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun fandCylinderNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.fandCylinderNusselt(re, pr).toResult()

/**
 * The fand_cylinder_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun fandCylinderNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.fandCylinderNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The perkins_leppert_cylinder_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param viscosityRatio measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun perkinsLeppertCylinderNusselt(re: Measured, pr: Measured, viscosityRatio: Measured): UncertainResult =
    HtConv.perkinsLeppertCylinderNusselt(re, pr, viscosityRatio).toResult()

/**
 * The perkins_leppert_cylinder_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun perkinsLeppertCylinderNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.perkinsLeppertCylinderNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The sanitjai_goldstein_cylinder_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun sanitjaiGoldsteinCylinderNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.sanitjaiGoldsteinCylinderNusselt(re, pr).toResult()

/**
 * The sanitjai_goldstein_cylinder_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun sanitjaiGoldsteinCylinderNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.sanitjaiGoldsteinCylinderNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The flat_plate_laminar_heat_flux_local_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarHeatFluxLocalNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.flatPlateLaminarHeatFluxLocalNusselt(re, pr).toResult()

/**
 * The flat_plate_laminar_heat_flux_local_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateLaminarHeatFluxLocalNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.flatPlateLaminarHeatFluxLocalNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The flat_plate_turbulent_heat_flux_local_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateTurbulentHeatFluxLocalNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.flatPlateTurbulentHeatFluxLocalNusselt(re, pr).toResult()

/**
 * The flat_plate_turbulent_heat_flux_local_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun flatPlateTurbulentHeatFluxLocalNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.flatPlateTurbulentHeatFluxLocalNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The churchill_ozoe_heat_flux_local_nusselt with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillOzoeHeatFluxLocalNusselt(re: Measured, pr: Measured): UncertainResult =
    HtConv.churchillOzoeHeatFluxLocalNusselt(re, pr).toResult()

/**
 * The churchill_ozoe_heat_flux_local_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun churchillOzoeHeatFluxLocalNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.churchillOzoeHeatFluxLocalNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The unheated_start_laminar_factor with measured inputs.
 * @param xiOverX measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun unheatedStartLaminarFactor(xiOverX: Measured): UncertainResult =
    HtConv.unheatedStartLaminarFactor(xiOverX).toResult()

/**
 * The unheated_start_laminar_factor with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun unheatedStartLaminarFactorPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.unheatedStartLaminarFactorPropagate(value, stdDev, correlation).toResult()

/**
 * The unheated_start_turbulent_factor with measured inputs.
 * @param xiOverX measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun unheatedStartTurbulentFactor(xiOverX: Measured): UncertainResult =
    HtConv.unheatedStartTurbulentFactor(xiOverX).toResult()

/**
 * The unheated_start_turbulent_factor with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun unheatedStartTurbulentFactorPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.unheatedStartTurbulentFactorPropagate(value, stdDev, correlation).toResult()

/**
 * The seban_shimazaki_nusselt with measured inputs.
 * @param pe measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun sebanShimazakiNusselt(pe: Measured): UncertainResult =
    HtConv.sebanShimazakiNusselt(pe).toResult()

/**
 * The seban_shimazaki_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun sebanShimazakiNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.sebanShimazakiNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The skupinski_nusselt with measured inputs.
 * @param pe measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun skupinskiNusselt(pe: Measured): UncertainResult =
    HtConv.skupinskiNusselt(pe).toResult()

/**
 * The skupinski_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun skupinskiNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.skupinskiNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The lyon_nusselt with measured inputs.
 * @param pe measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun lyonNusselt(pe: Measured): UncertainResult =
    HtConv.lyonNusselt(pe).toResult()

/**
 * The lyon_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun lyonNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.lyonNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The vdi_laminar_mean_nusselt_t with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param dOverL measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun vdiLaminarMeanNusseltT(re: Measured, pr: Measured, dOverL: Measured): UncertainResult =
    HtConv.vdiLaminarMeanNusseltT(re, pr, dOverL).toResult()

/**
 * The vdi_laminar_mean_nusselt_t with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun vdiLaminarMeanNusseltTPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.vdiLaminarMeanNusseltTPropagate(value, stdDev, correlation).toResult()

/**
 * The shah_entry_mean_nusselt_t with measured inputs.
 * @param re measured input
 * @param pr measured input
 * @param dOverL measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun shahEntryMeanNusseltT(re: Measured, pr: Measured, dOverL: Measured): UncertainResult =
    HtConv.shahEntryMeanNusseltT(re, pr, dOverL).toResult()

/**
 * The shah_entry_mean_nusselt_t with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun shahEntryMeanNusseltTPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.shahEntryMeanNusseltTPropagate(value, stdDev, correlation).toResult()

/**
 * The shah_london_rectangular_nusselt_t with measured inputs.
 * @param aspect measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun shahLondonRectangularNusseltT(aspect: Measured): UncertainResult =
    HtConv.shahLondonRectangularNusseltT(aspect).toResult()

/**
 * The shah_london_rectangular_nusselt_t with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun shahLondonRectangularNusseltTPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.shahLondonRectangularNusseltTPropagate(value, stdDev, correlation).toResult()

/**
 * The shah_london_rectangular_nusselt_h1 with measured inputs.
 * @param aspect measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun shahLondonRectangularNusseltH1(aspect: Measured): UncertainResult =
    HtConv.shahLondonRectangularNusseltH1(aspect).toResult()

/**
 * The shah_london_rectangular_nusselt_h1 with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun shahLondonRectangularNusseltH1Propagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.shahLondonRectangularNusseltH1Propagate(value, stdDev, correlation).toResult()

/**
 * The rectangular_hydraulic_diameter with measured inputs.
 * @param width measured input
 * @param height measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun rectangularHydraulicDiameter(width: Measured, height: Measured): UncertainResult =
    HtConv.rectangularHydraulicDiameter(width, height).toResult()

/**
 * The rectangular_hydraulic_diameter with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun rectangularHydraulicDiameterPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.rectangularHydraulicDiameterPropagate(value, stdDev, correlation).toResult()

/**
 * The haaland_friction_factor with measured inputs.
 * @param re measured input
 * @param relRoughness measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun haalandFrictionFactor(re: Measured, relRoughness: Measured): UncertainResult =
    HtConv.haalandFrictionFactor(re, relRoughness).toResult()

/**
 * The haaland_friction_factor with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun haalandFrictionFactorPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.haalandFrictionFactorPropagate(value, stdDev, correlation).toResult()

/**
 * The swamee_jain_friction_factor with measured inputs.
 * @param re measured input
 * @param relRoughness measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun swameeJainFrictionFactor(re: Measured, relRoughness: Measured): UncertainResult =
    HtConv.swameeJainFrictionFactor(re, relRoughness).toResult()

/**
 * The swamee_jain_friction_factor with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun swameeJainFrictionFactorPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.swameeJainFrictionFactorPropagate(value, stdDev, correlation).toResult()

/**
 * The colebrook_friction_factor with measured inputs.
 * @param re measured input
 * @param relRoughness measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun colebrookFrictionFactor(re: Measured, relRoughness: Measured): UncertainResult =
    HtConv.colebrookFrictionFactor(re, relRoughness).toResult()

/**
 * The colebrook_friction_factor with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun colebrookFrictionFactorPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.colebrookFrictionFactorPropagate(value, stdDev, correlation).toResult()

/**
 * The mixed_convection_nusselt with measured inputs.
 * @param nuForced measured input
 * @param nuNatural measured input
 * @param exponent measured input
 * @param assisting the fixed choice
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun mixedConvectionNusselt(nuForced: Measured, nuNatural: Measured, exponent: Measured, assisting: Int): UncertainResult =
    HtConv.mixedConvectionNusselt(nuForced, nuNatural, exponent, assisting).toResult()

/**
 * The mixed_convection_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @param assisting the fixed choice
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun mixedConvectionNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null, assisting: Int): UncertainResult =
    HtConv.mixedConvectionNusseltPropagate(value, stdDev, correlation, assisting).toResult()

/**
 * The richardson_number with measured inputs.
 * @param gr measured input
 * @param re measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun richardsonNumber(gr: Measured, re: Measured): UncertainResult =
    HtConv.richardsonNumber(gr, re).toResult()

/**
 * The richardson_number with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun richardsonNumberPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.richardsonNumberPropagate(value, stdDev, correlation).toResult()

/**
 * The popiel_churchill_vertical_cylinder_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @param lOverD measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun popielChurchillVerticalCylinderNusselt(ra: Measured, pr: Measured, lOverD: Measured): UncertainResult =
    HtConv.popielChurchillVerticalCylinderNusselt(ra, pr, lOverD).toResult()

/**
 * The popiel_churchill_vertical_cylinder_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun popielChurchillVerticalCylinderNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.popielChurchillVerticalCylinderNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The kuehn_goldstein_horizontal_cylinder_nusselt with measured inputs.
 * @param ra measured input
 * @param pr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun kuehnGoldsteinHorizontalCylinderNusselt(ra: Measured, pr: Measured): UncertainResult =
    HtConv.kuehnGoldsteinHorizontalCylinderNusselt(ra, pr).toResult()

/**
 * The kuehn_goldstein_horizontal_cylinder_nusselt with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun kuehnGoldsteinHorizontalCylinderNusseltPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.kuehnGoldsteinHorizontalCylinderNusseltPropagate(value, stdDev, correlation).toResult()

/**
 * The straight_fin_efficiency_adiabatic_tip with measured inputs.
 * @param ml measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun straightFinEfficiencyAdiabaticTip(ml: Measured): UncertainResult =
    HtConv.straightFinEfficiencyAdiabaticTip(ml).toResult()

/**
 * The straight_fin_efficiency_adiabatic_tip with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun straightFinEfficiencyAdiabaticTipPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.straightFinEfficiencyAdiabaticTipPropagate(value, stdDev, correlation).toResult()

/**
 * The straight_fin_efficiency_convective_tip with measured inputs.
 * @param ml measured input
 * @param tipParameter measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun straightFinEfficiencyConvectiveTip(ml: Measured, tipParameter: Measured): UncertainResult =
    HtConv.straightFinEfficiencyConvectiveTip(ml, tipParameter).toResult()

/**
 * The straight_fin_efficiency_convective_tip with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun straightFinEfficiencyConvectiveTipPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.straightFinEfficiencyConvectiveTipPropagate(value, stdDev, correlation).toResult()

/**
 * The pin_fin_efficiency_adiabatic_tip with measured inputs.
 * @param ml measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun pinFinEfficiencyAdiabaticTip(ml: Measured): UncertainResult =
    HtConv.pinFinEfficiencyAdiabaticTip(ml).toResult()

/**
 * The pin_fin_efficiency_adiabatic_tip with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun pinFinEfficiencyAdiabaticTipPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.pinFinEfficiencyAdiabaticTipPropagate(value, stdDev, correlation).toResult()

/**
 * The pin_fin_efficiency_convective_tip with measured inputs.
 * @param ml measured input
 * @param tipParameter measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun pinFinEfficiencyConvectiveTip(ml: Measured, tipParameter: Measured): UncertainResult =
    HtConv.pinFinEfficiencyConvectiveTip(ml, tipParameter).toResult()

/**
 * The pin_fin_efficiency_convective_tip with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun pinFinEfficiencyConvectiveTipPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.pinFinEfficiencyConvectiveTipPropagate(value, stdDev, correlation).toResult()

/**
 * The corrected_fin_length with measured inputs.
 * @param length measured input
 * @param areaOverPerimeter measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun correctedFinLength(length: Measured, areaOverPerimeter: Measured): UncertainResult =
    HtConv.correctedFinLength(length, areaOverPerimeter).toResult()

/**
 * The corrected_fin_length with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun correctedFinLengthPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.correctedFinLengthPropagate(value, stdDev, correlation).toResult()

/**
 * The overall_surface_efficiency with measured inputs.
 * @param finEfficiency measured input
 * @param finArea measured input
 * @param totalArea measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun overallSurfaceEfficiency(finEfficiency: Measured, finArea: Measured, totalArea: Measured): UncertainResult =
    HtConv.overallSurfaceEfficiency(finEfficiency, finArea, totalArea).toResult()

/**
 * The overall_surface_efficiency with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun overallSurfaceEfficiencyPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.overallSurfaceEfficiencyPropagate(value, stdDev, correlation).toResult()

/**
 * The annular_fin_efficiency_adiabatic_tip with measured inputs.
 * @param innerMr measured input
 * @param outerMr measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun annularFinEfficiencyAdiabaticTip(innerMr: Measured, outerMr: Measured): UncertainResult =
    HtConv.annularFinEfficiencyAdiabaticTip(innerMr, outerMr).toResult()

/**
 * The annular_fin_efficiency_adiabatic_tip with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun annularFinEfficiencyAdiabaticTipPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.annularFinEfficiencyAdiabaticTipPropagate(value, stdDev, correlation).toResult()

/**
 * The annular_fin_efficiency_convective_tip with measured inputs.
 * @param innerMr measured input
 * @param outerMr measured input
 * @param tipParameter measured input
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun annularFinEfficiencyConvectiveTip(innerMr: Measured, outerMr: Measured, tipParameter: Measured): UncertainResult =
    HtConv.annularFinEfficiencyConvectiveTip(innerMr, outerMr, tipParameter).toResult()

/**
 * The annular_fin_efficiency_convective_tip with arrays and a correlation matrix.
 * @param value the input values
 * @param stdDev the standard deviations
 * @param correlation row-major correlation matrix, or null for independent inputs
 * @return the uncertain result
 * @throws HtConvException when the C library rejects the call
 */
fun annularFinEfficiencyConvectiveTipPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult =
    HtConv.annularFinEfficiencyConvectiveTipPropagate(value, stdDev, correlation).toResult()
