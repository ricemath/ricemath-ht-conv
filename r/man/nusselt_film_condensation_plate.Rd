\name{nusselt_film_condensation_plate}
\alias{nusselt_film_condensation_plate}
\alias{nusselt_film_condensation_plate_f32}
\title{nusselt_film_condensation_plate}
\description{
Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.
}
\usage{
nusselt_film_condensation_plate(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t)
nusselt_film_condensation_plate_f32(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t)
}
\arguments{
\item{rl}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{rv}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{ml}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{kl}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{cpl}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{hfg}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{st}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{g}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{length}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
\item{delta_t}{Input of nusselt_film_condensation_plate. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
