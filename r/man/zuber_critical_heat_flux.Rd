\name{zuber_critical_heat_flux}
\alias{zuber_critical_heat_flux}
\alias{zuber_critical_heat_flux_f32}
\title{zuber_critical_heat_flux}
\description{
Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.
}
\usage{
zuber_critical_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, constant)
zuber_critical_heat_flux_f32(rl, rv, ml, kl, cpl, hfg, st, g, constant)
}
\arguments{
\item{rl}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
\item{rv}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
\item{ml}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
\item{kl}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
\item{cpl}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
\item{hfg}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
\item{st}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
\item{g}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
\item{constant}{Input of zuber_critical_heat_flux. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
