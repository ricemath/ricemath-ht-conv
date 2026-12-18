\name{perkins_leppert_cylinder_nusselt}
\alias{perkins_leppert_cylinder_nusselt}
\alias{perkins_leppert_cylinder_nusselt_f32}
\title{perkins_leppert_cylinder_nusselt}
\description{
Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.
}
\usage{
perkins_leppert_cylinder_nusselt(re, pr, viscosity_ratio)
perkins_leppert_cylinder_nusselt_f32(re, pr, viscosity_ratio)
}
\arguments{
\item{re}{Input of perkins_leppert_cylinder_nusselt. See the README for its unit and limits.}
\item{pr}{Input of perkins_leppert_cylinder_nusselt. See the README for its unit and limits.}
\item{viscosity_ratio}{Input of perkins_leppert_cylinder_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
