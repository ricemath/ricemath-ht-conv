\name{rohsenow_heat_flux}
\alias{rohsenow_heat_flux}
\alias{rohsenow_heat_flux_f32}
\title{rohsenow_heat_flux}
\description{
Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.
}
\usage{
rohsenow_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t)
rohsenow_heat_flux_f32(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t)
}
\arguments{
\item{rl}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{rv}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{ml}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{kl}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{cpl}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{hfg}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{st}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{g}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{csf}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{n}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
\item{delta_t}{Input of rohsenow_heat_flux. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
