\name{rohsenow_excess_temperature}
\alias{rohsenow_excess_temperature}
\alias{rohsenow_excess_temperature_f32}
\title{rohsenow_excess_temperature}
\description{
Tells how far above the boiling point a surface must be to give a required heat flux.
}
\usage{
rohsenow_excess_temperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux)
rohsenow_excess_temperature_f32(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux)
}
\arguments{
\item{rl}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{rv}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{ml}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{kl}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{cpl}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{hfg}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{st}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{g}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{csf}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{n}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
\item{heat_flux}{Input of rohsenow_excess_temperature. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
