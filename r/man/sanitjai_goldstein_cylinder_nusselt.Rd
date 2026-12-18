\name{sanitjai_goldstein_cylinder_nusselt}
\alias{sanitjai_goldstein_cylinder_nusselt}
\alias{sanitjai_goldstein_cylinder_nusselt_f32}
\title{sanitjai_goldstein_cylinder_nusselt}
\description{
Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.
}
\usage{
sanitjai_goldstein_cylinder_nusselt(re, pr)
sanitjai_goldstein_cylinder_nusselt_f32(re, pr)
}
\arguments{
\item{re}{Input of sanitjai_goldstein_cylinder_nusselt. See the README for its unit and limits.}
\item{pr}{Input of sanitjai_goldstein_cylinder_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
